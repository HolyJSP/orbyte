//! Live updates from the sites: who followed, subscribed, cheered, raided or tipped, and chat from
//! the sites. Everything becomes a JSON message: `activity`, `line` (a chat message), `unline` or `clear`
//! (messages taken away), `room` (Twitch chat's modes) or `link` (is this connection working).
use crate::rtmp::client::tls_config;
use crate::twitch::Twitch;
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::sync::Mutex;
use tokio::time::{sleep, timeout};
use tokio_tungstenite::{Connector, MaybeTlsStream, WebSocketStream, connect_async_tls_with_config, tungstenite::Message};

pub type Out = Arc<dyn Fn(Value) + Send + Sync>;
type Ws = WebSocketStream<MaybeTlsStream<TcpStream>>;

pub const EVENTSUB: &str = "wss://eventsub.wss.twitch.tv/ws";
pub const STREAMELEMENTS: &str = "wss://astro.streamelements.com/";
/// The address kick.com's own page uses. Kick has no official chat connection for desktop apps, so
/// this can change without notice.
pub const KICK: &str = "wss://ws-us2.pusher.com/app/32cbd69e4b950bf97679?protocol=7&client=js&version=8.4.0&flash=false";
pub const YOUTUBE: &str = "https://www.googleapis.com/youtube/v3";

fn act(site: &str, kind: &str, who: &str) -> Value {
    json!({ "t": "activity", "site": site, "kind": kind, "who": if who.is_empty() { "Someone" } else { who } })
}
fn link(out: &Out, src: &str, ok: bool, note: &str) {
    out(json!({ "t": "link", "src": src, "ok": ok, "note": note }));
}
fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
fn n(v: &Value) -> f64 {
    v.as_f64().or_else(|| v.as_str().and_then(|s| s.parse().ok())).unwrap_or(0.0)
}

async fn open(url: &str) -> Result<Ws, String> {
    let c = connect_async_tls_with_config(url, None, true, Some(Connector::Rustls(tls_config())));
    match timeout(Duration::from_secs(12), c).await {
        Ok(Ok((w, _))) => Ok(w),
        Ok(Err(e)) => Err(e.to_string()),
        Err(_) => Err("No answer".into()),
    }
}
/// The next JSON message. None when the connection is gone or has been silent for `quiet` seconds.
async fn next(w: &mut Ws, quiet: u64) -> Option<Value> {
    loop {
        match timeout(Duration::from_secs(quiet), w.next()).await.ok()?? {
            Ok(Message::Text(t)) => {
                if let Ok(v) = serde_json::from_str(&t) {
                    return Some(v);
                }
            }
            Ok(Message::Close(_)) | Err(_) => return None,
            Ok(_) => {}
        }
    }
}
async fn send(w: &mut Ws, v: Value) -> bool {
    w.send(Message::text(v.to_string())).await.is_ok()
}

/// Waits longer after each failure in a row, up to a minute.
struct Retry(u64);
impl Retry {
    async fn wait(&mut self) {
        sleep(Duration::from_secs(self.0)).await;
        self.0 = (self.0 * 2).min(60);
    }
}

// ── Twitch chat: public, so it needs no sign-in to read ──

pub const TWITCH_CHAT: &str = "wss://irc-ws.chat.twitch.tv:443";

/// One line from Twitch's chat server, as a message for the page. None for everything else it says.
pub fn chat_line(l: &str) -> Option<Value> {
    let (tags, rest) = match l.strip_prefix('@') {
        Some(l) => l.split_once(' ')?,
        None => ("", l),
    };
    let (from, rest) = match rest.strip_prefix(':') {
        Some(l) => l.split_once(' ')?,
        None => ("", rest),
    };
    let (kind, rest) = rest.split_once(' ')?;
    if !rest.starts_with('#') {
        return None;
    }
    let text = rest.split_once(" :").map(|x| x.1);
    let tag = |k: &str| tags.split(';').find_map(|t| t.split_once('=').filter(|t| t.0 == k)).map_or("", |t| t.1);
    match kind {
        "PRIVMSG" => {
            let text = text?;
            // "/me" messages come wrapped.
            let text = text.strip_prefix("\u{1}ACTION ").unwrap_or(text);
            let text = text.strip_suffix('\u{1}').unwrap_or(text);
            let b = tag("badges");
            let mod_ = b.contains("broadcaster") || b.contains("moderator");
            // Subscriber badges say which picture to show; how many months it really is comes separately.
            let info = tag("badge-info");
            let months = ["subscriber/", "founder/"].iter().find_map(|k| info.split_once(k)).map(|x| x.1.chars().take_while(|c| c.is_ascii_digit()).collect::<String>()).filter(|m| !m.is_empty());
            let bd: Vec<Value> = b.split(',').filter(|x| !x.is_empty()).map(|x| {
                let (k, n) = x.split_once('/').unwrap_or((x, ""));
                json!([k, n, if k.contains("subscriber") || k.contains("founder") { months.as_deref().unwrap_or("") } else { "" }])
            }).collect();
            let who = if tag("display-name").is_empty() { from.split('!').next().unwrap_or("") } else { tag("display-name") };
            let rank = if mod_ { 3 } else if b.contains("vip") { 2 } else if tag("subscriber") == "1" { 1 } else { 0 };
            let mut v = json!({ "t": "line", "site": "twitch", "who": who, "text": text, "id": tag("id"), "uid": tag("user-id"), "em": tag("emotes"), "bd": bd, "color": tag("color"), "first": tag("first-msg") == "1", "safe": mod_, "rank": rank });
            if let Ok(at) = tag("tmi-sent-ts").parse::<u64>() {
                v["at"] = json!(at);
            }
            Some(v)
        }
        "CLEARMSG" => Some(json!({ "t": "clear", "id": tag("target-msg-id") })),
        "CLEARCHAT" => (!tag("target-user-id").is_empty()).then(|| json!({ "t": "clear", "uid": tag("target-user-id") })),
        "ROOMSTATE" => {
            let t: serde_json::Map<String, Value> = tags.split(';').filter_map(|t| t.split_once('=')).map(|(k, v)| (k.into(), v.into())).collect();
            Some(json!({ "t": "room", "tags": t }))
        }
        _ => None,
    }
}

/// Reads a channel's chat for as long as it's let.
pub async fn twitch_chat(channel: String, url: &str, out: Out) {
    let mut retry = Retry(1);
    loop {
        if let Ok(mut w) = open(url).await {
            let nick = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |t| t.subsec_nanos() % 80_000) + 10_000;
            for l in ["CAP REQ :twitch.tv/tags twitch.tv/commands".to_string(), format!("NICK justinfan{nick}"), format!("JOIN #{}", channel.to_lowercase())] {
                if w.send(Message::text(l)).await.is_err() {
                    break;
                }
            }
            // Twitch asks if we're still here every five minutes or so.
            while let Ok(Some(Ok(m))) = timeout(Duration::from_secs(420), w.next()).await {
                let t = match m {
                    Message::Text(t) => t,
                    Message::Close(_) => break,
                    _ => continue,
                };
                retry.0 = 1;
                for l in t.split("\r\n") {
                    if l.starts_with("PING") {
                        let _ = w.send(Message::text("PONG :tmi.twitch.tv")).await;
                    } else if let Some(v) = chat_line(l) {
                        out(v);
                    }
                }
            }
        }
        retry.wait().await;
    }
}

// ── Twitch ──

/// (kind, version, which person the condition names)
const EVENTS: [(&str, &str, &str); 7] = [
    ("channel.follow", "2", "follow"),
    ("channel.subscribe", "1", ""),
    ("channel.subscription.gift", "1", ""),
    ("channel.subscription.message", "1", ""),
    ("channel.cheer", "1", ""),
    ("channel.raid", "1", "raid"),
    ("channel.channel_points_custom_reward_redemption.add", "1", ""),
];

pub fn twitch_event(kind: &str, e: &Value) -> Option<Value> {
    let anon = e["is_anonymous"].as_bool().unwrap_or(false);
    let who = if anon { "Someone" } else { s(e, "user_name") };
    let mut a = act("twitch", "", who);
    let tier = s(e, "tier").chars().next().filter(|c| *c != '1');
    if let Some(t) = tier {
        a["tier"] = json!(t.to_string());
    }
    match kind {
        "channel.follow" => a["kind"] = json!("follow"),
        // Gifted ones are covered by the gift itself.
        "channel.subscribe" if e["is_gift"].as_bool() == Some(true) => return None,
        "channel.subscribe" => a["kind"] = json!("sub"),
        "channel.subscription.gift" => (a["kind"], a["n"]) = (json!("gift"), e["total"].clone()),
        "channel.subscription.message" => (a["kind"], a["n"], a["text"]) = (json!("resub"), e["cumulative_months"].clone(), e["message"]["text"].clone()),
        "channel.cheer" => (a["kind"], a["n"], a["text"]) = (json!("cheer"), e["bits"].clone(), e["message"].clone()),
        "channel.raid" => (a["kind"], a["who"], a["n"]) = (json!("raid"), e["from_broadcaster_user_name"].clone(), e["viewers"].clone()),
        "channel.channel_points_custom_reward_redemption.add" => (a["kind"], a["what"], a["text"]) = (json!("redeem"), e["reward"]["title"].clone(), e["user_input"].clone()),
        _ => return None,
    }
    Some(a)
}

/// Runs until canceled. `save` keeps a renewed sign-in.
pub async fn twitch(who: Arc<Mutex<Option<Twitch>>>, url: &str, save: impl Fn(&Twitch), out: Out) {
    let (mut retry, mut seen) = (Retry(2), VecDeque::<String>::new());
    let (mut to, mut carried): (String, Option<Ws>) = (url.into(), None);
    loop {
        let moved = carried.is_some() || to != url;
        let mut w = match carried.take() {
            Some(w) => w,
            None => match open(&to).await {
                Ok(w) => w,
                Err(_) => {
                    link(&out, "twitch", false, "Reconnecting");
                    to = url.into();
                    retry.wait().await;
                    continue;
                }
            },
        };
        let mut quiet = 30;
        while let Some(m) = next(&mut w, quiet).await {
            match s(&m["metadata"], "message_type") {
                "session_welcome" => {
                    let ses = &m["payload"]["session"];
                    quiet = ses["keepalive_timeout_seconds"].as_u64().unwrap_or(10) + 10;
                    if moved {
                        continue; // subscriptions moved along with the session
                    }
                    let mut g = who.lock().await;
                    let Some(t) = g.as_mut() else { return };
                    if let Ok(true) = t.renew().await {
                        save(t);
                    }
                    let me = t.tokens.user_id.clone();
                    let mut bad = Vec::new();
                    for (kind, ver, how) in EVENTS {
                        let c = match how {
                            "raid" => json!({ "to_broadcaster_user_id": me }),
                            "follow" => json!({ "broadcaster_user_id": me, "moderator_user_id": me }),
                            _ => json!({ "broadcaster_user_id": me }),
                        };
                        if let Err(e) = t.subscribe(kind, ver, c, s(ses, "id")).await {
                            bad.push(e);
                        }
                    }
                    retry.0 = 2;
                    // Channels that aren't affiliates have no subs, bits or points, so some refusals are normal.
                    let old = t.tokens.scope_version < crate::twitch::SCOPE_VERSION;
                    match bad.len() {
                        0 => link(&out, "twitch", true, ""),
                        _ if old => link(&out, "twitch", false, "Sign in with Twitch again to see follows and subs"),
                        k if k == EVENTS.len() => link(&out, "twitch", false, &bad[0]),
                        _ => link(&out, "twitch", true, "Some events aren't available on this channel"),
                    }
                }
                "notification" => {
                    let id = s(&m["metadata"], "message_id").to_string();
                    if seen.contains(&id) {
                        continue;
                    }
                    seen.push_back(id);
                    if seen.len() > 200 {
                        seen.pop_front();
                    }
                    if let Some(a) = twitch_event(s(&m["metadata"], "subscription_type"), &m["payload"]["event"]) {
                        out(a);
                    }
                }
                "session_reconnect" => {
                    let u = s(&m["payload"]["session"], "reconnect_url");
                    // Keep the old connection until the new one answers, so nothing is missed.
                    if let Ok(n) = open(u).await {
                        carried = Some(n);
                        break;
                    }
                }
                _ => {}
            }
        }
        to = url.into();
        if carried.is_none() {
            link(&out, "twitch", false, "Reconnecting");
            retry.wait().await;
        }
    }
}

// ── StreamElements: tips, plus follows and subs from sites Orbyte can't ask directly ──

pub fn streamelements_event(d: &Value) -> Option<Value> {
    let (site, x) = (s(d, "provider"), &d["data"]);
    let who = Some(s(x, "displayName")).filter(|w| !w.is_empty()).unwrap_or(s(x, "username"));
    let (v, c) = (n(&x["amount"]), Some(s(x, "currency")).filter(|c| !c.is_empty()).unwrap_or("USD"));
    let money = || {
        match c {
            "USD" => format!("${v:.2}"),
            "EUR" => format!("€{v:.2}"),
            "GBP" => format!("£{v:.2}"),
            _ => format!("{v:.2} {c}"),
        }
    };
    let mut a = act(if site.is_empty() { "tip" } else { site }, "", who);
    // Kick and YouTube may tell us the same thing themselves, so say who this came from.
    a["via"] = json!("streamelements");
    match s(d, "type") {
        "tip" => (a["kind"], a["money"], a["amount"], a["cur"], a["site"]) = (json!("tip"), json!(money()), json!(v), json!(c), json!("tip")),
        "superchat" => (a["kind"], a["money"], a["amount"], a["cur"]) = (json!("superchat"), json!(money()), json!(v), json!(c)),
        // Twitch tells us about these itself.
        _ if site == "twitch" => return None,
        "follow" => a["kind"] = json!("follow"),
        "subscriber" if x["gifted"].as_bool() == Some(true) => (a["kind"], a["n"], a["who"]) = (json!("gift"), json!(1), json!(s(x, "sender"))),
        "subscriber" => (a["kind"], a["n"]) = (json!(if n(&x["amount"]) > 1.0 { "resub" } else { "sub" }), json!(n(&x["amount"]))),
        "sponsor" | "member" => a["kind"] = json!("member"),
        "raid" | "host" => (a["kind"], a["n"]) = (json!("raid"), json!(n(&x["amount"]))),
        _ => return None,
    }
    if !s(x, "message").is_empty() {
        a["text"] = json!(s(x, "message"));
    }
    Some(a)
}

pub async fn streamelements(token: String, url: &str, out: Out) {
    let mut retry = Retry(2);
    let kind = if token.matches('.').count() == 2 { "jwt" } else { "apikey" };
    loop {
        if let Ok(mut w) = open(url).await {
            send(&mut w, json!({ "type": "subscribe", "nonce": "orbyte", "data": { "topic": "channel.activities", "token": token, "token_type": kind } })).await;
            while let Some(m) = next(&mut w, 600).await {
                match s(&m, "type") {
                    "response" if m["error"].is_string() => {
                        link(&out, "streamelements", false, "StreamElements didn't accept that token");
                        return;
                    }
                    "response" => {
                        retry.0 = 2;
                        link(&out, "streamelements", true, "");
                    }
                    "message" => {
                        if let Some(a) = streamelements_event(&m["data"]) {
                            out(a);
                        }
                    }
                    _ => {}
                }
            }
        }
        link(&out, "streamelements", false, "Reconnecting");
        retry.wait().await;
    }
}

// ── Kick ──

/// Kick writes emotes as `[emote:123:name]`.
fn plain(t: &str) -> String {
    let (mut o, mut r) = (String::new(), t);
    while let Some(i) = r.find("[emote:") {
        let Some(e) = r[i..].find(']') else { break };
        o.push_str(&r[..i]);
        o.push_str(r[i + 7..i + e].split_once(':').map_or("", |x| x.1));
        r = &r[i + e + 1..];
    }
    o + r
}

/// The emotes in a message, as name and picture.
fn kick_emotes(t: &str) -> Vec<(String, String)> {
    let mut o = vec![];
    for p in t.split("[emote:").skip(1) {
        if let Some((id, n)) = p.split_once(']').and_then(|x| x.0.split_once(':')) {
            if !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) {
                o.push((n.to_string(), format!("https://files.kick.com/emotes/{id}/fullsize")));
            }
        }
    }
    o
}

/// Finds the chatroom number in whatever was pasted: the number, or Kick's channel details page.
pub fn kick_room(text: &str) -> Option<u64> {
    let t = text.trim();
    if let Ok(v) = t.parse() {
        return Some(v);
    }
    if let Some(v) = serde_json::from_str::<Value>(t).ok().and_then(|v| v["chatroom"]["id"].as_u64()) {
        return Some(v);
    }
    let i = t.find("\"chatroom\"")?;
    let r = &t[i..];
    let r = &r[r.find("\"id\"")? + 4..];
    r.trim_start_matches([':', ' ']).chars().take_while(char::is_ascii_digit).collect::<String>().parse().ok()
}

/// The channel's own sub badges in the page Kick shows: months to picture, shortest first. Only
/// pictures from Kick's own address count.
pub fn kick_subs(page: &str) -> Vec<(u32, String)> {
    let Some(at) = page.find("\"subscriber_badges\"") else { return vec![] };
    let Some(open) = page[at..].find('[') else { return vec![] };
    // The list is read by itself, so anything copied around it doesn't matter.
    let list = serde_json::Deserializer::from_str(&page[at + open..]).into_iter::<Value>().next().and_then(|v| v.ok()).unwrap_or_default();
    let mut o: Vec<(u32, String)> = list
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|b| Some((b["months"].as_u64()?.min(1200) as u32, b["badge_image"]["src"].as_str()?.to_string())))
        .filter(|(_, u)| u.starts_with("https://files.kick.com/") && u.len() < 300)
        .take(100)
        .collect();
    o.sort();
    o
}

/// Kick's badges as (name, how many): months for a subscriber, gifts for a gifter.
fn kick_badges(v: &Value) -> Vec<Value> {
    v.as_array().into_iter().flatten().filter(|b| !s(b, "type").is_empty()).take(6).map(|b| json!([s(b, "type"), b["count"].as_u64().map(|n| n.to_string()).unwrap_or_default()])).collect()
}

pub fn kick_event(event: &str, d: &Value) -> Option<Value> {
    match event.rsplit('\\').next()? {
        "ChatMessageEvent" => {
            let p = &d["sender"];
            let has = |b: &str| p["identity"]["badges"].as_array().is_some_and(|a| a.iter().any(|x| s(x, "type") == b));
            let rank = if has("broadcaster") || has("moderator") { 3 } else if has("vip") { 2 } else { has("subscriber") as u8 };
            Some(json!({ "t": "line", "site": "kick", "who": s(p, "username"), "text": plain(s(d, "content")), "id": d["id"], "rank": rank, "uid": p["id"], "bd": kick_badges(&p["identity"]["badges"]), "em": kick_emotes(s(d, "content")) }))
        }
        "SubscriptionEvent" => {
            let m = n(&d["months"]);
            let mut a = act("kick", if m > 1.0 { "resub" } else { "sub" }, s(d, "username"));
            a["n"] = json!(m);
            Some(a)
        }
        "GiftedSubscriptionsEvent" => {
            let mut a = act("kick", "gift", s(d, "gifter_username"));
            a["n"] = json!(d["gifted_usernames"].as_array().map_or(1, Vec::len));
            Some(a)
        }
        "StreamHostEvent" => {
            let mut a = act("kick", "raid", s(d, "host_username"));
            a["n"] = d["number_viewers"].clone();
            Some(a)
        }
        "MessageDeletedEvent" => Some(json!({ "t": "unline", "site": "kick", "id": d["message"]["id"] })),
        _ => None,
    }
}

pub async fn kick(room: u64, url: &str, out: Out) {
    let mut retry = Retry(2);
    loop {
        if let Ok(mut w) = open(url).await {
            while let Some(m) = next(&mut w, 180).await {
                let d: Value = m["data"].as_str().and_then(|t| serde_json::from_str(t).ok()).unwrap_or_else(|| m["data"].clone());
                match s(&m, "event") {
                    "pusher:connection_established" => {
                        send(&mut w, json!({ "event": "pusher:subscribe", "data": { "auth": "", "channel": format!("chatrooms.{room}.v2") } })).await;
                    }
                    "pusher_internal:subscription_succeeded" => {
                        retry.0 = 2;
                        link(&out, "kick", true, "");
                    }
                    "pusher:ping" => {
                        send(&mut w, json!({ "event": "pusher:pong", "data": {} })).await;
                    }
                    e => {
                        if let Some(v) = kick_event(e, &d) {
                            out(v);
                        }
                    }
                }
            }
        }
        link(&out, "kick", false, "Reconnecting");
        retry.wait().await;
    }
}

// ── YouTube: public chat, read with an API key while you're live ──

pub fn youtube_item(i: &Value) -> Vec<Value> {
    let (sn, au) = (&i["snippet"], &i["authorDetails"]);
    let who = s(au, "displayName");
    let on = |k: &str| au[k].as_bool() == Some(true);
    let badges: Vec<Value> = [("isChatOwner", "broadcaster"), ("isChatModerator", "moderator"), ("isVerified", "verified"), ("isChatSponsor", "member")].iter().filter(|b| on(b.0)).map(|b| json!([b.1, ""])).collect();
    let rank = if on("isChatOwner") || on("isChatModerator") { 3 } else { on("isChatSponsor") as u8 };
    match s(sn, "type") {
        "textMessageEvent" => vec![json!({ "t": "line", "site": "youtube", "who": who, "text": sn["displayMessage"], "id": i["id"], "rank": rank, "uid": au["channelId"], "bd": badges })],
        k @ ("superChatEvent" | "superStickerEvent") => {
            let d = &sn[if k == "superChatEvent" { "superChatDetails" } else { "superStickerDetails" }];
            let mut a = act("youtube", "superchat", who);
            (a["money"], a["text"]) = (d["amountDisplayString"].clone(), d["userComment"].clone());
            (a["amount"], a["cur"]) = (json!(n(&d["amountMicros"]) / 1e6), d["currency"].clone());
            vec![a]
        }
        "newSponsorEvent" => vec![act("youtube", "member", who)],
        "memberMilestoneChatEvent" => {
            let (d, mut a) = (&sn["memberMilestoneChatDetails"], act("youtube", "resub", who));
            (a["n"], a["text"]) = (d["memberMonth"].clone(), d["userComment"].clone());
            vec![a]
        }
        "membershipGiftingEvent" => {
            let mut a = act("youtube", "gift", who);
            a["n"] = sn["membershipGiftingDetails"]["giftMembershipsCount"].clone();
            vec![a]
        }
        _ => vec![],
    }
}

/// How to ask YouTube: with an API key, or as you.
pub enum Pass {
    Key(String),
    Login(Arc<Mutex<Option<crate::sites::YouTube>>>),
}

pub struct YouTube {
    pub http: reqwest::Client,
    pub base: String,
    pub pass: Pass,
    /// "@name", or a link to a video.
    pub channel: String,
}

impl YouTube {
    async fn get(&self, path: &str, q: &[(&str, &str)]) -> Result<Value, String> {
        let key = match &self.pass {
            Pass::Key(k) => k,
            Pass::Login(y) => return y.lock().await.as_mut().ok_or("Sign in to YouTube again")?.get(path, q).await,
        };
        // The key goes in a header, so it never ends up in an address or an error message.
        let r = self.http.get(format!("{}{path}", self.base)).query(q).header("X-Goog-Api-Key", key).send().await.map_err(|_| "Couldn't reach YouTube")?;
        let ok = r.status().is_success();
        let v: Value = r.json().await.unwrap_or(Value::Null);
        if ok {
            return Ok(v);
        }
        Err(match s(&v["error"]["errors"][0], "reason") {
            "quotaExceeded" | "dailyLimitExceeded" => "Your YouTube key is used up for today. Chat comes back tomorrow.".into(),
            _ => format!("YouTube said no: {}", s(&v["error"], "message")),
        })
    }
    /// The chat of the stream that's live right now.
    async fn chat(&self) -> Result<Option<String>, String> {
        if let Pass::Login(y) = &self.pass {
            return y.lock().await.as_mut().ok_or("Sign in to YouTube again")?.find_chat().await;
        }
        let c = self.channel.trim();
        let id = c.split_once("v=").map(|x| x.1).or(c.split_once("youtu.be/").map(|x| x.1)).or(c.split_once("/live/").map(|x| x.1));
        let ids = match id {
            Some(v) => v.chars().take_while(|c| c.is_ascii_alphanumeric() || "-_".contains(*c)).collect::<String>(),
            None => {
                let h = c.rsplit('/').next().unwrap_or(c);
                let q = if h.starts_with("UC") && h.len() == 24 { ("id", h.to_string()) } else { ("forHandle", format!("@{}", h.trim_start_matches('@'))) };
                let v = self.get("/channels", &[("part", "contentDetails"), (q.0, &q.1)]).await?;
                let up = v["items"][0]["contentDetails"]["relatedPlaylists"]["uploads"].as_str().ok_or("YouTube doesn't know that channel")?.to_string();
                let v = self.get("/playlistItems", &[("part", "contentDetails"), ("playlistId", &up), ("maxResults", "10")]).await?;
                v["items"].as_array().into_iter().flatten().filter_map(|i| i["contentDetails"]["videoId"].as_str()).collect::<Vec<_>>().join(",")
            }
        };
        if ids.is_empty() {
            return Ok(None);
        }
        let v = self.get("/videos", &[("part", "liveStreamingDetails"), ("id", &ids)]).await?;
        Ok(v["items"].as_array().into_iter().flatten().find_map(|i| i["liveStreamingDetails"]["activeLiveChatId"].as_str().map(String::from)))
    }

    /// Runs until canceled. Only asks YouTube anything while `live` is set, to save the key's
    /// daily allowance (each look at chat costs 5 of 10,000).
    pub async fn run(self, live: Arc<AtomicBool>, out: Out) {
        loop {
            while !live.load(Relaxed) {
                sleep(Duration::from_secs(2)).await;
            }
            let id = match self.chat().await {
                Ok(Some(id)) => id,
                r => {
                    link(&out, "youtube", false, &r.err().unwrap_or("Waiting for your YouTube stream to appear".into()));
                    sleep(Duration::from_secs(45)).await;
                    continue;
                }
            };
            link(&out, "youtube", true, "");
            let (mut page, mut first, mut every) = (String::new(), true, 6);
            while live.load(Relaxed) {
                let mut q = vec![("part", "snippet,authorDetails"), ("liveChatId", id.as_str()), ("maxResults", "200")];
                if !page.is_empty() {
                    q.push(("pageToken", &page));
                }
                match self.get("/liveChat/messages", &q).await {
                    Ok(v) => {
                        let items: Vec<Value> = v["items"].as_array().into_iter().flatten().flat_map(youtube_item).collect();
                        every = if items.is_empty() { (every + 2).min(15) } else { 6 };
                        // The first look is history: show the chat, but don't replay old alerts.
                        items.into_iter().filter(|i| !first || i["t"] == "line").for_each(|i| out(i));
                        first = false;
                        page = s(&v, "nextPageToken").into();
                        if v["offlineAt"].is_string() || page.is_empty() {
                            break;
                        }
                        every = every.max(v["pollingIntervalMillis"].as_u64().unwrap_or(0) / 1000 + 1);
                    }
                    Err(e) => {
                        link(&out, "youtube", false, &e);
                        sleep(Duration::from_secs(120)).await;
                        break;
                    }
                }
                sleep(Duration::from_secs(every)).await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;
    use tokio_tungstenite::accept_async;

    #[test]
    fn reads_twitch_events() {
        let a = twitch_event("channel.subscription.gift", &json!({ "user_name": "Mel", "total": 5, "tier": "2000", "is_anonymous": false })).unwrap();
        assert_eq!((s(&a, "kind"), s(&a, "who"), a["n"].as_u64(), s(&a, "tier")), ("gift", "Mel", Some(5), "2"));
        assert_eq!(twitch_event("channel.cheer", &json!({ "is_anonymous": true, "user_name": null, "bits": 100 })).unwrap()["who"], "Someone");
        assert_eq!(twitch_event("channel.raid", &json!({ "from_broadcaster_user_name": "Big", "viewers": 42 })).unwrap()["n"], 42);
        assert!(twitch_event("channel.subscribe", &json!({ "user_name": "x", "tier": "1000", "is_gift": true })).is_none());
    }
    #[test]
    fn reads_streamelements_kick_and_youtube() {
        let a = streamelements_event(&json!({ "type": "tip", "provider": "twitch", "data": { "username": "dusty", "amount": 5, "currency": "USD", "message": "gg" } })).unwrap();
        assert_eq!((s(&a, "money"), s(&a, "text"), s(&a, "site")), ("$5.00", "gg", "tip"));
        assert_eq!((a["amount"].as_f64(), s(&a, "cur"), s(&a, "via")), (Some(5.0), "USD", "streamelements"));
        assert!(streamelements_event(&json!({ "type": "follow", "provider": "twitch", "data": { "username": "x" } })).is_none());
        assert_eq!(streamelements_event(&json!({ "type": "follow", "provider": "kick", "data": { "displayName": "K" } })).unwrap()["site"], "kick");
        let c = kick_event("App\\Events\\ChatMessageEvent", &json!({ "id": "a", "content": "hi [emote:37226:KEKW] all", "sender": { "username": "bob", "identity": { "badges": [{ "type": "moderator" }] } } })).unwrap();
        assert_eq!((s(&c, "text"), c["rank"].as_u64()), ("hi KEKW all", Some(3)));
        assert_eq!(c["em"][0][1], "https://files.kick.com/emotes/37226/fullsize");
        assert_eq!(kick_room("12345"), Some(12345));
        assert_eq!(kick_room(r#"{"id":1,"chatroom":{"id":777,"channel_id":1}}"#), Some(777));
        assert_eq!(kick_room(r#"junk "chatroom": {"id": 88, "x"#), Some(88));
        assert_eq!(kick_room("https://kick.com/me"), None);
        let page = r#"copied {"id":1,"subscriber_badges":[{"id":9,"months":6,"badge_image":{"srcset":"","src":"https://files.kick.com/channel_subscriber_badges/9/original"}},{"months":1,"badge_image":{"src":"https://files.kick.com/channel_subscriber_badges/8/original"}},{"months":3,"badge_image":{"src":"https://evil.example/x"}},{"months":2}],"chatroom":{"id":777}} text"#;
        let b = kick_subs(page);
        assert_eq!((b.len(), b[0].0, b[1].0, kick_room(page)), (2, 1, 6, Some(777)));
        assert!(b[1].1.ends_with("/9/original") && kick_subs("12345").is_empty() && kick_subs(r#""subscriber_badges":[{"#).is_empty());
        let y = youtube_item(&json!({ "id": "1", "snippet": { "type": "superChatEvent", "superChatDetails": { "amountMicros": "10000000", "currency": "USD", "amountDisplayString": "$10.00", "userComment": "wow" } }, "authorDetails": { "displayName": "Tom" } }));
        assert_eq!((s(&y[0], "money"), s(&y[0], "who")), ("$10.00", "Tom"));
        assert_eq!((y[0]["amount"].as_f64(), s(&y[0], "cur")), (Some(10.0), "USD"));
    }

    fn sink() -> (Out, Arc<std::sync::Mutex<Vec<Value>>>) {
        let v = Arc::new(std::sync::Mutex::new(vec![]));
        let w = v.clone();
        (Arc::new(move |x| w.lock().unwrap().push(x)), v)
    }

    #[test]
    fn reads_twitch_chat() {
        let l = chat_line("@badge-info=subscriber/14;badges=moderator/1,subscriber/12;color=#FF0000;display-name=NightOwl;emotes=25:0-4;first-msg=0;id=abc;subscriber=1;tmi-sent-ts=1700000000123;user-id=42 :nightowl!n@n.tmi.twitch.tv PRIVMSG #jsp :Kappa hi : there").unwrap();
        assert_eq!((&l["who"], &l["text"], &l["rank"], &l["safe"], &l["at"]), (&json!("NightOwl"), &json!("Kappa hi : there"), &json!(3), &json!(true), &json!(1700000000123u64)));
        assert_eq!(l["bd"], json!([["moderator", "1", ""], ["subscriber", "12", "14"]]));
        let l = chat_line("@badges=;display-name=;id=x;user-id=7 :bob!b@b PRIVMSG #jsp :\u{1}ACTION waves\u{1}").unwrap();
        assert_eq!((&l["who"], &l["text"], &l["rank"]), (&json!("bob"), &json!("waves"), &json!(0)));
        assert_eq!(chat_line("@login=bob;target-msg-id=x :tmi.twitch.tv CLEARMSG #jsp :bad").unwrap(), json!({ "t": "clear", "id": "x" }));
        assert_eq!(chat_line("@ban-duration=600;target-user-id=7 :tmi.twitch.tv CLEARCHAT #jsp :bob").unwrap(), json!({ "t": "clear", "uid": "7" }));
        assert_eq!(chat_line("@room-id=9;slow=30 :tmi.twitch.tv ROOMSTATE #jsp").unwrap()["tags"]["slow"], "30");
        for l in [":tmi.twitch.tv CLEARCHAT #jsp", ":tmi.twitch.tv 001 justinfan1 :Welcome, GLHF!", "PING :tmi.twitch.tv", "", "@a"] {
            assert_eq!(chat_line(l), None, "{l}");
        }
    }
    #[tokio::test]
    async fn chat_comes_back_after_a_dropout() {
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("ws://{}/", l.local_addr().unwrap());
        tokio::spawn(async move {
            for i in 0..2 {
                let (c, _) = l.accept().await.unwrap();
                let mut w = tokio_tungstenite::accept_async(c).await.unwrap();
                for want in ["CAP", "NICK justinfan", "JOIN #jsp"] {
                    assert!(w.next().await.unwrap().unwrap().to_text().unwrap().starts_with(want));
                }
                w.send(Message::text(format!("PING :x\r\n@id={i} :bob!b@b PRIVMSG #jsp :hi\r\n"))).await.unwrap();
                assert_eq!(w.next().await.unwrap().unwrap().to_text().unwrap(), "PONG :tmi.twitch.tv");
            }
        });
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let job = tokio::spawn(async move { twitch_chat("JSP".into(), &url, Arc::new(move |v| drop(tx.send(v)))).await });
        for i in ["0", "1"] {
            assert_eq!(timeout(Duration::from_secs(8), rx.recv()).await.unwrap().unwrap()["id"], i);
        }
        job.abort();
    }
    /// A pretend Twitch: subscriptions over HTTP, events over a WebSocket, and a move to a new session.
    #[tokio::test]
    async fn follows_twitch_through_a_reconnect() {
        let (web, api) = (TcpListener::bind("127.0.0.1:0").await.unwrap(), TcpListener::bind("127.0.0.1:0").await.unwrap());
        let (ws, base) = (format!("ws://{}/", web.local_addr().unwrap()), format!("http://{}", api.local_addr().unwrap()));
        let asked = Arc::new(std::sync::Mutex::new(vec![]));
        let a2 = asked.clone();
        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            loop {
                let (mut c, _) = api.accept().await.unwrap();
                let a = a2.clone();
                tokio::spawn(async move {
                    let mut b = vec![0; 8192];
                    let mut got = String::new();
                    while let Ok(k) = c.read(&mut b).await {
                        if k == 0 { return }
                        got += &String::from_utf8_lossy(&b[..k]);
                        if got.contains("\"version\"") && got.ends_with("}") {
                            a.lock().unwrap().push(std::mem::take(&mut got));
                            c.write_all(b"HTTP/1.1 202 Accepted\r\nContent-Length: 2\r\n\r\n{}").await.unwrap();
                        }
                    }
                });
            }
        });
        let again = ws.clone();
        tokio::spawn(async move {
            let hello = |id: &str| Message::text(json!({ "metadata": { "message_type": "session_welcome" }, "payload": { "session": { "id": id, "keepalive_timeout_seconds": 10 } } }).to_string());
            let note = |id: &str, who: &str| Message::text(json!({ "metadata": { "message_type": "notification", "message_id": id, "subscription_type": "channel.follow" }, "payload": { "event": { "user_name": who } } }).to_string());
            let mut one = accept_async(web.accept().await.unwrap().0).await.unwrap();
            one.send(hello("s1")).await.unwrap();
            sleep(Duration::from_millis(400)).await;
            one.send(note("1", "ann")).await.unwrap();
            one.send(note("1", "ann")).await.unwrap(); // Twitch may repeat a message
            one.send(Message::text(json!({ "metadata": { "message_type": "session_reconnect" }, "payload": { "session": { "reconnect_url": again } } }).to_string())).await.unwrap();
            let mut two = accept_async(web.accept().await.unwrap().0).await.unwrap();
            two.send(hello("s2")).await.unwrap();
            two.send(note("2", "ben")).await.unwrap();
            sleep(Duration::from_secs(5)).await;
        });
        let tokens = serde_json::from_value(json!({ "scope_version": 3, "access_token": "a", "refresh_token": "r", "expires_at": u64::MAX, "user_id": "9", "login": "me" })).unwrap();
        let mut t = Twitch::new(reqwest::Client::new(), "id".into(), tokens);
        t.api = base;
        let (out, got) = sink();
        let h = tokio::spawn(async move { twitch(Arc::new(Mutex::new(Some(t))), &ws, |_| {}, out).await });
        sleep(Duration::from_millis(1500)).await;
        h.abort();
        let who: Vec<_> = got.lock().unwrap().iter().filter(|v| v["t"] == "activity").map(|v| s(v, "who").to_string()).collect();
        assert_eq!(who, ["ann", "ben"], "{got:?}");
        assert_eq!(asked.lock().unwrap().len(), 7, "asked once, not again after the move");
        assert!(got.lock().unwrap().iter().any(|v| v["t"] == "link" && v["ok"] == true));
    }

    #[tokio::test]
    async fn joins_a_kick_chat() {
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("ws://{}/", l.local_addr().unwrap());
        tokio::spawn(async move {
            let mut w = accept_async(l.accept().await.unwrap().0).await.unwrap();
            w.send(Message::text(r#"{"event":"pusher:connection_established","data":"{}"}"#)).await.unwrap();
            let ask = w.next().await.unwrap().unwrap().to_string();
            assert!(ask.contains("chatrooms.42.v2"));
            w.send(Message::text(json!({ "event": "App\\Events\\ChatMessageEvent", "data": json!({ "id": "m", "content": "yo", "sender": { "username": "kk" } }).to_string() }).to_string())).await.unwrap();
            sleep(Duration::from_secs(5)).await;
        });
        let (out, got) = sink();
        let h = tokio::spawn(async move { kick(42, &url, out).await });
        sleep(Duration::from_millis(500)).await;
        h.abort();
        assert_eq!(got.lock().unwrap()[0]["text"], "yo");
    }
}
