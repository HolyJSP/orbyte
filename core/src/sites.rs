//! Signing in to YouTube and Kick: stream key, title, and posting in chat. (Twitch is in
//! `twitch.rs`.) Both sites want an app you register yourself, so the Client ID and secret are
//! yours, and nothing goes through a server of ours.
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use crate::games::Game;
use serde_json::{Value, json};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// The app you registered with the site.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct App {
    pub id: String,
    pub secret: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Login {
    pub app: App,
    pub access: String,
    pub refresh: String,
    /// Unix seconds.
    pub expires_at: u64,
    /// The channel's number and name.
    pub id: String,
    pub name: String,
}
impl Login {
    fn take(&mut self, v: &Value) -> Result<(), String> {
        self.access = v["access_token"].as_str().ok_or("The site sent no sign-in")?.into();
        // Google keeps the same refresh token and doesn't repeat it; Kick gives a new one each time.
        if let Some(r) = v["refresh_token"].as_str() {
            self.refresh = r.into();
        }
        let secs = v["expires_in"].as_u64().or_else(|| v["expires_in"].as_str()?.parse().ok()).unwrap_or(3600);
        self.expires_at = now() + secs;
        Ok(())
    }
}

async fn post(http: &reqwest::Client, url: String, form: &[(&str, &str)]) -> Result<(bool, Value), String> {
    let r = http.post(url).form(form).send().await.map_err(|e| format!("Couldn't reach the sign-in page: {}", e.without_url()))?;
    let ok = r.status().is_success();
    Ok((ok, r.json().await.unwrap_or(Value::Null)))
}
fn why(v: &Value) -> &str {
    v["error_description"].as_str().or(v["error"].as_str()).or(v["message"].as_str()).unwrap_or("no reason given")
}

/// "2026-01-31T08:05:09Z"
pub fn rfc3339(unix: u64) -> String {
    let (d, s) = ((unix / 86400) as i64 + 719_468, unix % 86400);
    let era = d / 146_097;
    let doe = d - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (day, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + (m <= 2) as i64;
    format!("{y:04}-{m:02}-{day:02}T{:02}:{:02}:{:02}Z", s / 3600, s / 60 % 60, s % 60)
}

// ── YouTube ──

pub struct YouTube {
    pub http: reqwest::Client,
    pub login: Login,
    /// Sign-in and API addresses. Tests point them elsewhere.
    pub auth: String,
    pub api: String,
    /// The chat of the stream that's live.
    pub chat: Option<String>,
}

pub struct Code {
    pub user_code: String,
    pub url: String,
    device: String,
    interval: u64,
    until: u64,
}

impl YouTube {
    pub fn new(login: Login) -> YouTube {
        YouTube { http: reqwest::Client::new(), login, auth: "https://oauth2.googleapis.com".into(), api: crate::feeds::YOUTUBE.into(), chat: None }
    }

    /// Ask for a short code to type at google.com/device.
    pub async fn code(&self) -> Result<Code, String> {
        let (ok, v) = post(&self.http, format!("{}/device/code", self.auth), &[("client_id", &self.login.app.id), ("scope", "https://www.googleapis.com/auth/youtube")]).await?;
        let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
        if !ok || s("device_code").is_empty() {
            return Err(match why(&v) {
                "invalid_client" => "Google doesn't know that Client ID, or it isn't for \"TVs and Limited Input devices\"".into(),
                w => format!("Google said no: {w}"),
            });
        }
        Ok(Code { user_code: s("user_code"), url: s("verification_url"), device: s("device_code"), interval: v["interval"].as_u64().unwrap_or(5), until: now() + v["expires_in"].as_u64().unwrap_or(1800) })
    }
    /// Wait until it's approved, then look up which channel it is.
    pub async fn finish(&mut self, c: &Code) -> Result<(), String> {
        let mut every = c.interval;
        while now() < c.until {
            tokio::time::sleep(Duration::from_secs(every)).await;
            let app = self.login.app.clone();
            let (ok, v) = post(&self.http, format!("{}/token", self.auth), &[("client_id", &app.id), ("client_secret", &app.secret), ("device_code", &c.device), ("grant_type", "urn:ietf:params:oauth:grant-type:device_code")]).await?;
            if ok {
                self.login.take(&v)?;
                let me = self.call(Method::GET, "/channels", &[("part", "snippet"), ("mine", "true")], None).await?;
                let me = me["items"].get(0).ok_or("That Google account has no YouTube channel yet")?;
                self.login.id = me["id"].as_str().unwrap_or("").into();
                self.login.name = me["snippet"]["title"].as_str().unwrap_or("YouTube").into();
                return Ok(());
            }
            match v["error"].as_str().unwrap_or("") {
                "authorization_pending" => {}
                "slow_down" => every += 5,
                "access_denied" => return Err("Sign-in was canceled".into()),
                "invalid_client" => return Err("Google didn't accept that Client secret".into()),
                _ => return Err(format!("Sign-in failed: {}", why(&v))),
            }
        }
        Err("The code ran out. Press Sign in to get a new one.".into())
    }
    async fn renew(&mut self) -> Result<(), String> {
        if now() + 120 < self.login.expires_at {
            return Ok(());
        }
        let app = self.login.app.clone();
        let (ok, v) = post(&self.http, format!("{}/token", self.auth), &[("client_id", &app.id), ("client_secret", &app.secret), ("grant_type", "refresh_token"), ("refresh_token", &self.login.refresh.clone())]).await?;
        if ok { self.login.take(&v) } else { Err("Your YouTube sign-in ran out. Sign in again in Settings, Connections.".into()) }
    }
    /// One API request. Problems come back as (reason code, message).
    async fn call(&mut self, m: Method, path: &str, q: &[(&str, &str)], body: Option<Value>) -> Result<Value, String> {
        self.renew().await?;
        let mut r = self.http.request(m, format!("{}{path}", self.api)).query(q).bearer_auth(&self.login.access);
        if let Some(b) = body {
            r = r.json(&b);
        }
        let r = r.send().await.map_err(|_| "Couldn't reach YouTube")?;
        let ok = r.status().is_success();
        let v: Value = r.json().await.unwrap_or(Value::Null);
        if ok {
            return Ok(v);
        }
        let e = &v["error"];
        Err(match e["errors"][0]["reason"].as_str().unwrap_or("") {
            "liveStreamingNotEnabled" => "Turn on live streaming for your channel first, at youtube.com/features. The first time can take 24 hours.".into(),
            "quotaExceeded" | "dailyLimitExceeded" | "rateLimitExceeded" => "Your Google app is used up for today. It works again tomorrow.".into(),
            _ => format!("YouTube said no: {}", e["message"].as_str().unwrap_or("no reason given")),
        })
    }
    pub async fn get(&mut self, path: &str, q: &[(&str, &str)]) -> Result<Value, String> {
        self.call(Method::GET, path, q, None).await
    }

    /// (stream id, stream key): your reusable one, or a new one.
    pub async fn key(&mut self) -> Result<(String, String), String> {
        let v = self.get("/liveStreams", &[("part", "id,cdn,contentDetails"), ("mine", "true"), ("maxResults", "50")]).await?;
        let good = |s: &&Value| s["cdn"]["ingestionType"] == "rtmp" && s["cdn"]["resolution"] == "variable" && s["contentDetails"]["isReusable"] != false;
        let s = match v["items"].as_array().into_iter().flatten().find(good) {
            Some(s) => s.clone(),
            None => {
                let b = json!({ "snippet": { "title": "Orbyte" }, "cdn": { "ingestionType": "rtmp", "resolution": "variable", "frameRate": "variable" }, "contentDetails": { "isReusable": true } });
                self.call(Method::POST, "/liveStreams", &[("part", "id,snippet,cdn,contentDetails")], Some(b)).await?
            }
        };
        let t = |v: &Value| v.as_str().map(String::from).ok_or("YouTube didn't give a stream key".to_string());
        Ok((t(&s["id"])?, t(&s["cdn"]["ingestionInfo"]["streamName"])?))
    }

    /// Get a broadcast ready that goes live by itself when your video arrives. `privacy` is public,
    /// unlisted or private.
    pub async fn prepare(&mut self, title: &str, privacy: &str, category: &str) -> Result<(), String> {
        let title: String = title.chars().filter(|c| !"<>".contains(*c)).take(100).collect();
        let title = if title.trim().is_empty() { "Live now".to_string() } else { title };
        let (stream, _) = self.key().await?;
        for status in ["active", "upcoming"] {
            let v = self.get("/liveBroadcasts", &[("part", "id,snippet,contentDetails"), ("broadcastStatus", status), ("broadcastType", "all"), ("maxResults", "50")]).await?;
            let mine = |b: &&Value| b["contentDetails"]["boundStreamId"] == stream.as_str() && (status == "active" || b["contentDetails"]["enableAutoStart"] == true);
            if let Some(b) = v["items"].as_array().into_iter().flatten().find(mine) {
                self.chat = b["snippet"]["liveChatId"].as_str().map(String::from);
                if b["snippet"]["title"] != title.as_str() || (!category.is_empty() && b["snippet"]["categoryId"] != category) {
                    // Fields left out would be erased, so send back what was there.
                    let when = b["snippet"]["scheduledStartTime"].as_str().map_or_else(|| rfc3339(now()), String::from);
                    let mut body = json!({ "id": b["id"], "snippet": { "title": title, "description": b["snippet"]["description"], "scheduledStartTime": when } });
                    if !category.is_empty() {
                        body["snippet"]["categoryId"] = json!(category);
                    }
                    self.call(Method::PUT, "/liveBroadcasts", &[("part", "snippet")], Some(body)).await?;
                }
                return Ok(());
            }
        }
        let privacy = if ["public", "unlisted", "private"].contains(&privacy) { privacy } else { "unlisted" };
        let mut body = json!({ "snippet": { "title": title, "scheduledStartTime": rfc3339(now() + 5) }, "status": { "privacyStatus": privacy },
            "contentDetails": { "enableAutoStart": true, "enableAutoStop": true, "monitorStream": { "enableMonitorStream": false } } });
        if !category.is_empty() {
            body["snippet"]["categoryId"] = json!(category);
        }
        let b = self.call(Method::POST, "/liveBroadcasts", &[("part", "id,snippet,status,contentDetails")], Some(body)).await?;
        let id = b["id"].as_str().ok_or("YouTube didn't make the stream page")?;
        self.call(Method::POST, "/liveBroadcasts/bind", &[("part", "id,contentDetails"), ("id", id), ("streamId", &stream)], None).await?;
        self.chat = b["snippet"]["liveChatId"].as_str().map(String::from);
        Ok(())
    }

    /// Changes the stream that's live now. False when there isn't one: the next one gets them.
    pub async fn set_details(&mut self, title: &str, category: &str) -> Result<bool, String> {
        let v = self.get("/liveBroadcasts", &[("part", "id,snippet"), ("broadcastStatus", "active"), ("broadcastType", "all")]).await?;
        let Some(b) = v["items"].get(0) else { return Ok(false) };
        let title: String = title.chars().filter(|c| !"<>".contains(*c)).take(100).collect();
        let sn = &b["snippet"];
        let when = sn["scheduledStartTime"].as_str().map_or_else(|| rfc3339(now()), String::from);
        let mut body = json!({ "id": b["id"], "snippet": { "title": if title.trim().is_empty() { sn["title"].clone() } else { json!(title) }, "description": sn["description"], "scheduledStartTime": when } });
        if !category.is_empty() {
            body["snippet"]["categoryId"] = json!(category);
        }
        self.call(Method::PUT, "/liveBroadcasts", &[("part", "snippet")], Some(body)).await.map(|_| true)
    }

    /// The chat of the stream that's live right now.
    pub async fn find_chat(&mut self) -> Result<Option<String>, String> {
        let v = self.get("/liveBroadcasts", &[("part", "snippet"), ("broadcastStatus", "active"), ("broadcastType", "all")]).await?;
        self.chat = v["items"][0]["snippet"]["liveChatId"].as_str().map(String::from);
        Ok(self.chat.clone())
    }
    pub async fn delete(&mut self, message: &str) -> Result<(), String> {
        self.call(Method::DELETE, "/liveChat/messages", &[("id", message)], None).await.map(drop)
    }
    /// For good, or for some seconds.
    pub async fn ban(&mut self, user: &str, seconds: Option<u32>) -> Result<(), String> {
        let chat = self.chat.clone().ok_or("YouTube chat opens once you're live")?;
        let mut s = json!({ "liveChatId": chat, "type": "permanent", "bannedUserDetails": { "channelId": user } });
        if let Some(n) = seconds {
            (s["type"], s["banDurationSeconds"]) = (json!("temporary"), json!(n));
        }
        self.call(Method::POST, "/liveChat/bans", &[("part", "snippet")], Some(json!({ "snippet": s }))).await.map(drop)
    }
    pub async fn info(&mut self) -> Result<Value, String> {
        let b = self.get("/liveBroadcasts", &[("part", "id,snippet"), ("broadcastStatus", "active"), ("broadcastType", "all")]).await?;
        let b = b["items"][0].clone();
        let c = self.get("/channels", &[("part", "statistics"), ("mine", "true")]).await?;
        let n = |v: &Value| v.as_str().and_then(|s| s.parse::<u64>().ok());
        let mut o = json!({ "site": "youtube", "live": !b.is_null(), "title": b["snippet"]["title"], "followers": n(&c["items"][0]["statistics"]["subscriberCount"]) });
        if let Some(id) = b["id"].as_str() {
            let v = self.get("/videos", &[("part", "liveStreamingDetails,statistics"), ("id", id)]).await?;
            let v = &v["items"][0];
            (o["viewers"], o["since"], o["likes"]) = (json!(n(&v["liveStreamingDetails"]["concurrentViewers"])), v["liveStreamingDetails"]["actualStartTime"].clone(), json!(n(&v["statistics"]["likeCount"])));
        }
        Ok(o)
    }
    /// A pass for one upload, so the sign-in isn't held up while a long file goes out.
    pub async fn pass(&mut self) -> Result<Upload, String> {
        self.renew().await?;
        Ok(Upload { http: self.http.clone(), pass: self.login.access.clone(), to: self.api.replace("/youtube/v3", "/upload/youtube/v3") })
    }
    pub async fn say(&mut self, text: &str) -> Result<(), String> {
        let id = match self.chat.clone() {
            Some(c) => c,
            None => self.find_chat().await?.ok_or("YouTube chat opens once you're live")?,
        };
        let text: String = text.chars().take(200).collect();
        let b = json!({ "snippet": { "liveChatId": id, "type": "textMessageEvent", "textMessageDetails": { "messageText": text } } });
        self.call(Method::POST, "/liveChat/messages", &[("part", "snippet")], Some(b)).await.map(drop)
    }
}

/// Sends one video to YouTube, in pieces, so a short dropout doesn't start it over.
pub struct Upload {
    http: reqwest::Client,
    pass: String,
    to: String,
}
/// YouTube takes pieces in steps of 256 KB.
const PIECE: usize = 32 * 256 * 1024;

impl Upload {
    /// `told` hears how much has gone out, 0 to 1, and says whether to go on. Returns the video's id
    /// and who YouTube says can see it.
    pub async fn send(&self, file: &std::path::Path, title: &str, about: &str, privacy: &str, told: impl Fn(f64) -> bool) -> Result<(String, String), String> {
        use std::io::{Read, Seek, SeekFrom};
        let lost = |_| "Couldn't reach YouTube. Check your internet and try again.".to_string();
        let gone = |_| "That clip isn't there anymore".to_string();
        let mut f = std::fs::File::open(file).map_err(gone)?;
        let len = f.metadata().map_err(gone)?.len();
        if len == 0 {
            return Err("That clip is empty".into());
        }
        let clean = |s: &str, n: usize| s.chars().filter(|c| !"<>".contains(*c)).take(n).collect::<String>();
        let title = clean(title, 100);
        let title = if title.trim().is_empty() { "Clip".to_string() } else { title };
        let privacy = if ["public", "unlisted", "private"].contains(&privacy) { privacy } else { "private" };
        let r = self
            .http
            .post(format!("{}/videos", self.to))
            .query(&[("uploadType", "resumable"), ("part", "snippet,status")])
            .bearer_auth(&self.pass)
            .header("X-Upload-Content-Length", len)
            .header("X-Upload-Content-Type", "video/mp4")
            .json(&json!({ "snippet": { "title": title, "description": clean(about, 4900), "categoryId": "20" }, "status": { "privacyStatus": privacy, "selfDeclaredMadeForKids": false } }))
            .send()
            .await
            .map_err(lost)?;
        if !r.status().is_success() {
            let v: Value = r.json().await.unwrap_or(Value::Null);
            return Err(match v["error"]["errors"][0]["reason"].as_str().unwrap_or("") {
                "quotaExceeded" | "dailyLimitExceeded" | "rateLimitExceeded" => "Your Google app is used up for today. It works again tomorrow.".into(),
                "uploadLimitExceeded" => "YouTube won't take more videos from your channel today".into(),
                "youtubeSignupRequired" => "That Google account has no YouTube channel yet".into(),
                _ => format!("YouTube said no: {}", v["error"]["message"].as_str().unwrap_or("no reason given")),
            });
        }
        let to = r.headers().get("location").and_then(|h| h.to_str().ok()).ok_or("YouTube didn't say where to send it")?.to_string();
        let (mut at, mut fails, mut ask) = (0u64, 0, false);
        loop {
            if !told(at as f64 / len.max(1) as f64) {
                return Err("Upload stopped".into());
            }
            let mut b = vec![0; PIECE.min((len - at) as usize)];
            f.seek(SeekFrom::Start(at)).and_then(|_| f.read_exact(&mut b)).map_err(gone)?;
            let (n, asking) = (b.len() as u64, ask);
            // After a problem, first ask how much arrived.
            let range = if asking { format!("bytes */{len}") } else { format!("bytes {at}-{}/{len}", at + n - 1) };
            let r = self.http.put(&to).bearer_auth(&self.pass).header("Content-Range", range).body(if asking { vec![] } else { b }).send().await;
            match r {
                Ok(r) if r.status().is_success() => {
                    let v: Value = r.json().await.map_err(lost)?;
                    told(1.0);
                    let id = v["id"].as_str().ok_or("YouTube didn't confirm the video")?.to_string();
                    return Ok((id, v["status"]["privacyStatus"].as_str().unwrap_or(privacy).to_string()));
                }
                Ok(r) if r.status().as_u16() == 308 => {
                    let had = at;
                    at = r.headers().get("range").and_then(|h| h.to_str().ok()?.rsplit('-').next()?.parse::<u64>().ok()).map_or(0, |b| b + 1).min(len);
                    ask = false;
                    if at > had {
                        fails = 0;
                    } else if !asking {
                        fails += 1; // it took nothing
                        if fails > 6 {
                            return Err("YouTube is having trouble. Try again later.".into());
                        }
                    }
                }
                Ok(r) if r.status().is_client_error() => return Err(format!("YouTube stopped the upload ({})", r.status().as_u16())),
                r => {
                    ask = true;
                    fails += 1;
                    if fails > 6 {
                        return Err(r.map_or_else(lost, |_| "YouTube is having trouble. Try again later.".into()));
                    }
                    tokio::time::sleep(Duration::from_millis(500 << fails)).await;
                }
            }
        }
    }
}

// ── Kick ──

/// Kick sends the browser back here after you approve. Register exactly this address in your app.
pub const KICK_BACK: &str = "http://localhost:7475/kick";
const KICK_PORT: u16 = 7475;
const KICK_SCOPES: &str = "user:read channel:read channel:write chat:write streamkey:read moderation:ban moderation:chat_message:manage";

pub struct Kick {
    pub http: reqwest::Client,
    pub login: Login,
    pub auth: String,
    pub api: String,
}

fn random() -> String {
    let mut b = [0u8; 32];
    let _ = ring::rand::SecureRandom::fill(&ring::rand::SystemRandom::new(), &mut b);
    B64.encode(b)
}
fn escape(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
fn unescape(s: &str) -> String {
    let (mut o, b) = (vec![], s.as_bytes());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' => match s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()) {
                Some(v) => {
                    o.push(v);
                    i += 2;
                }
                None => o.push(b'%'),
            },
            b'+' => o.push(b' '),
            c => o.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&o).into()
}

/// Waits for the browser to come back with a code. Ignores anything that doesn't carry `state`.
async fn wait_for_code(l: &TcpListener, path: &str, state: &str) -> Result<String, String> {
    loop {
        let (mut s, _) = l.accept().await.map_err(|e| e.to_string())?;
        let mut b = vec![0; 8192];
        let n = match tokio::time::timeout(Duration::from_secs(5), s.read(&mut b)).await {
            Ok(Ok(n)) => n,
            _ => continue,
        };
        let line = String::from_utf8_lossy(&b[..n]).lines().next().unwrap_or("").to_string();
        let q = line.split(' ').nth(1).and_then(|p| p.strip_prefix(&format!("{path}?"))).unwrap_or("").to_string();
        let get = |k: &str| q.split('&').find_map(|p| p.strip_prefix(&format!("{k}="))).map(unescape);
        let good = get("state").as_deref() == Some(state);
        let (code, text) = if good { ("200 OK", "You can close this tab and go back to Orbyte.") } else { ("404 Not Found", "Nothing here.") };
        let page = format!("<!doctype html><meta charset=utf-8><title>Orbyte</title><body style=\"font:18px system-ui;background:#050608;color:#f4f6fa;display:grid;place-items:center;height:90vh\"><p>{text}</p>");
        let _ = s.write_all(format!("HTTP/1.1 {code}\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{page}", page.len()).as_bytes()).await;
        let _ = s.shutdown().await;
        if good {
            return get("code").ok_or_else(|| "Sign-in was canceled".into());
        }
    }
}

impl Kick {
    pub fn new(login: Login) -> Kick {
        Kick { http: reqwest::Client::new(), login, auth: "https://id.kick.com".into(), api: "https://api.kick.com/public/v1".into() }
    }
    /// Opens Kick's page in the browser with `open`, waits for the answer, and looks up the channel.
    pub async fn sign_in(&mut self, open: impl Fn(&str)) -> Result<(), String> {
        let l = TcpListener::bind(("127.0.0.1", KICK_PORT)).await.map_err(|_| format!("Another program is using port {KICK_PORT}. Close it and try again."))?;
        self.sign_in_on(l, open).await
    }
    pub async fn sign_in_on(&mut self, l: TcpListener, open: impl Fn(&str)) -> Result<(), String> {
        let (state, verify) = (random(), random());
        let hash = B64.encode(ring::digest::digest(&ring::digest::SHA256, verify.as_bytes()));
        let app = self.login.app.clone();
        open(&format!("{}/oauth/authorize?response_type=code&client_id={}&redirect_uri={}&scope={}&code_challenge={hash}&code_challenge_method=S256&state={state}", self.auth, escape(&app.id), escape(KICK_BACK), escape(KICK_SCOPES)));
        let code = tokio::time::timeout(Duration::from_secs(300), wait_for_code(&l, "/kick", &state)).await.map_err(|_| "Kick sign-in took too long. Try again.")??;
        let (ok, v) = post(&self.http, format!("{}/oauth/token", self.auth), &[("grant_type", "authorization_code"), ("client_id", &app.id), ("client_secret", &app.secret), ("redirect_uri", KICK_BACK), ("code_verifier", &verify), ("code", &code)]).await?;
        if !ok {
            return Err(format!("Kick didn't accept the sign-in: {}. Check the Client ID and secret.", why(&v)));
        }
        self.login.take(&v)
    }
    /// Renews the sign-in if it's about to run out. True means it must be saved: Kick's old one stops working.
    pub async fn renew(&mut self) -> Result<bool, String> {
        if now() + 120 < self.login.expires_at {
            return Ok(false);
        }
        let l = self.login.clone();
        let (ok, v) = post(&self.http, format!("{}/oauth/token", self.auth), &[("grant_type", "refresh_token"), ("client_id", &l.app.id), ("client_secret", &l.app.secret), ("refresh_token", &l.refresh)]).await?;
        if !ok {
            return Err("Your Kick sign-in ran out. Sign in again in Settings, Connections.".into());
        }
        self.login.take(&v).map(|_| true)
    }
    async fn call(&self, m: Method, path: &str, body: Option<Value>) -> Result<Value, String> {
        let mut r = self.http.request(m, format!("{}{path}", self.api)).bearer_auth(&self.login.access);
        if let Some(b) = body {
            r = r.json(&b);
        }
        let r = r.send().await.map_err(|_| "Couldn't reach Kick")?;
        let (ok, code) = (r.status().is_success(), r.status());
        let v: Value = serde_json::from_str(&r.text().await.unwrap_or_default()).unwrap_or(Value::Null);
        if ok { Ok(v) } else { Err(format!("Kick said no ({}): {}", code.as_u16(), v["message"].as_str().unwrap_or("no reason given"))) }
    }
    /// Learns your channel, and returns its (server, stream key) when Kick gives them.
    pub async fn channel(&mut self) -> Result<Option<(String, String)>, String> {
        let v = self.call(Method::GET, "/channels", None).await?;
        let c = v["data"].get(0).ok_or("Kick didn't say which channel is yours")?;
        self.login.id = c["broadcaster_user_id"].as_u64().map(|n| n.to_string()).unwrap_or_default();
        self.login.name = c["slug"].as_str().unwrap_or("Kick").into();
        let s = |k: &str| c["stream"][k].as_str().filter(|s| !s.is_empty()).map(String::from);
        Ok(s("url").filter(|u| u.starts_with("rtmp")).zip(s("key")))
    }
    /// Title, category or both. What's empty stays as it is.
    pub async fn set_details(&self, title: &str, game: &str) -> Result<(), String> {
        let mut b = serde_json::Map::new();
        if !title.trim().is_empty() {
            b.insert("stream_title".into(), json!(title));
        }
        if let Ok(id) = game.parse::<u64>() {
            b.insert("category_id".into(), json!(id));
        }
        if b.is_empty() {
            return Ok(());
        }
        self.call(Method::PATCH, "/channels", Some(Value::Object(b))).await.map(drop)
    }
    pub async fn games(&self, q: &str) -> Result<Vec<Game>, String> {
        let read = |v: Value| -> Vec<Game> {
            v["data"].as_array().into_iter().flatten().filter_map(|c| Some(Game { id: c["id"].as_u64()?.to_string(), name: c["name"].as_str()?.into(), art: c["thumbnail"].as_str().unwrap_or("").into() })).collect()
        };
        // Kick's newer list takes several names split by commas, so a comma can't be part of one.
        let name = q.split(',').next().unwrap_or("").trim();
        let new = Kick { http: self.http.clone(), login: self.login.clone(), auth: String::new(), api: self.api.replace("/v1", "/v2") };
        let mut l = new.call(Method::GET, &format!("/categories?limit=20&name={}", escape(name)), None).await.map(read).unwrap_or_default();
        // The older search finds parts of names. It may be switched off one day, so it's only extra.
        match self.call(Method::GET, &format!("/categories?q={}", escape(q)), None).await.map(read) {
            Ok(old) => old.into_iter().for_each(|g| if !l.iter().any(|x| x.id == g.id) { l.push(g) }),
            Err(e) if l.is_empty() => return Err(e),
            Err(_) => {}
        }
        Ok(l)
    }
    pub async fn delete(&self, message: &str) -> Result<(), String> {
        self.call(Method::DELETE, &format!("/chat/{}", escape(message)), None).await.map(drop)
    }
    /// For good, or for some seconds (Kick counts in minutes).
    pub async fn ban(&self, user: &str, seconds: Option<u32>) -> Result<(), String> {
        let id: u64 = self.login.id.parse().map_err(|_| "Sign in with Kick again")?;
        let user: u64 = user.parse().map_err(|_| "Kick didn't say who that is")?;
        let mut b = json!({ "broadcaster_user_id": id, "user_id": user });
        if let Some(s) = seconds {
            b["duration"] = json!(s.div_ceil(60).clamp(1, 10080));
        }
        self.call(Method::POST, "/moderation/bans", Some(b)).await.map(drop)
    }
    pub async fn info(&self) -> Result<Value, String> {
        let v = self.call(Method::GET, "/channels", None).await?;
        let (c, s) = (&v["data"][0], &v["data"][0]["stream"]);
        Ok(json!({ "site": "kick", "live": s["is_live"] == true, "viewers": s["viewer_count"], "since": s["start_time"], "title": c["stream_title"], "category": c["category"]["name"] }))
    }
    pub async fn say(&self, text: &str) -> Result<(), String> {
        let text: String = text.chars().take(500).collect();
        let id: u64 = self.login.id.parse().map_err(|_| "Sign in with Kick again")?;
        self.call(Method::POST, "/chat", Some(json!({ "type": "user", "broadcaster_user_id": id, "content": text }))).await.map(drop)
    }
}

// ── X ──

/// Register exactly this address in your X app.
pub const X_BACK: &str = "http://127.0.0.1:7476/x";
const X_PORT: u16 = 7476;

/// Posts when you go live. Uses an app you make on X, as a "Native App", which has no secret.
pub struct X {
    pub http: reqwest::Client,
    pub login: Login,
    pub page: String,
    pub api: String,
}
impl X {
    pub fn new(login: Login) -> X {
        X { http: reqwest::Client::new(), login, page: "https://x.com/i/oauth2/authorize".into(), api: "https://api.x.com/2".into() }
    }
    pub async fn sign_in(&mut self, open: impl Fn(&str)) -> Result<(), String> {
        let l = TcpListener::bind(("127.0.0.1", X_PORT)).await.map_err(|_| format!("Another program is using port {X_PORT}. Close it and try again."))?;
        self.sign_in_on(l, open).await
    }
    pub async fn sign_in_on(&mut self, l: TcpListener, open: impl Fn(&str)) -> Result<(), String> {
        let (state, verify) = (random(), random());
        let hash = B64.encode(ring::digest::digest(&ring::digest::SHA256, verify.as_bytes()));
        let id = self.login.app.id.clone();
        open(&format!("{}?response_type=code&client_id={}&redirect_uri={}&scope={}&state={state}&code_challenge={hash}&code_challenge_method=S256", self.page, escape(&id), escape(X_BACK), escape("tweet.read tweet.write users.read offline.access")));
        let code = tokio::time::timeout(Duration::from_secs(300), wait_for_code(&l, "/x", &state)).await.map_err(|_| "X sign-in took too long. Try again.")??;
        let (ok, v) = post(&self.http, format!("{}/oauth2/token", self.api), &[("grant_type", "authorization_code"), ("client_id", &id), ("redirect_uri", X_BACK), ("code_verifier", &verify), ("code", &code)]).await?;
        if !ok {
            return Err(format!("X didn't accept the sign-in: {}. Check the Client ID, and that the app type is Native App.", why(&v)));
        }
        self.login.take(&v)
    }
    /// True means the sign-in changed and must be saved: X's old one stops working.
    pub async fn renew(&mut self) -> Result<bool, String> {
        if now() + 120 < self.login.expires_at {
            return Ok(false);
        }
        let l = self.login.clone();
        let (ok, v) = post(&self.http, format!("{}/oauth2/token", self.api), &[("grant_type", "refresh_token"), ("client_id", &l.app.id), ("refresh_token", &l.refresh)]).await?;
        if !ok {
            return Err("Your X sign-in ran out. Sign in again in Settings, Connections.".into());
        }
        self.login.take(&v).map(|_| true)
    }
    pub async fn post(&self, text: &str) -> Result<(), String> {
        let r = self.http.post(format!("{}/tweets", self.api)).bearer_auth(&self.login.access).json(&json!({ "text": text })).send().await.map_err(|_| "Couldn't reach X")?;
        let code = r.status().as_u16();
        if r.status().is_success() {
            return Ok(());
        }
        let v: Value = r.json().await.unwrap_or(Value::Null);
        Err(match code {
            402 => "X charges for posting through apps, and yours has no credits left. Add some at developer.x.com.".into(),
            403 => format!("X refused the post: {}", v["detail"].as_str().unwrap_or("the app may not be allowed to write, or it's the same as your last post")),
            _ => format!("X said no ({code}): {}", v["detail"].as_str().unwrap_or("no reason given")),
        })
    }
}

/// Posting in a Discord channel through a webhook: a link the server's owner makes for that one channel.
/// Anyone with the link can post there, so it's kept like a password and never put in an error.
pub struct Discord {
    http: reqwest::Client,
    api: String,
    id: String,
    token: String,
    thread: Option<String>,
}
/// Who gets a notification.
#[derive(Clone, Debug, PartialEq)]
pub enum Ping {
    Nobody,
    Here,
    Everyone,
    Role(String),
}
impl Ping {
    /// A role can be pasted as its number or as Discord writes it, <@&number>.
    pub fn new(kind: &str, role: &str) -> Result<Ping, String> {
        Ok(match kind {
            "here" => Ping::Here,
            "everyone" => Ping::Everyone,
            "role" => {
                let n = role.trim().trim_start_matches("<@&").trim_end_matches('>');
                if !snowflake(n) {
                    return Err("That role ID isn't right. It's a long number: right-click the role in Discord and pick Copy Role ID.".into());
                }
                Ping::Role(n.into())
            }
            _ => Ping::Nobody,
        })
    }
}
fn snowflake(s: &str) -> bool {
    (15..=21).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())
}
impl Discord {
    /// Only takes Discord's own addresses, so a wrong paste can't send your posts somewhere else.
    pub fn new(link: &str) -> Result<Discord, String> {
        let bad = || "That isn't a Discord webhook link. It starts with https://discord.com/api/webhooks/".to_string();
        let u = reqwest::Url::parse(link.trim()).map_err(|_| bad())?;
        let host = u.host_str().unwrap_or("");
        if u.scheme() != "https" || u.port().is_some() || !["discord.com", "ptb.discord.com", "canary.discord.com", "discordapp.com"].contains(&host) {
            return Err(bad());
        }
        let p: Vec<&str> = u.path_segments().map(|s| s.filter(|s| !s.is_empty()).collect()).unwrap_or_default();
        let at = p.iter().position(|s| *s == "webhooks").ok_or_else(bad)?;
        let (Some(id), Some(token)) = (p.get(at + 1), p.get(at + 2)) else { return Err(bad()) };
        if p[0] != "api" || !snowflake(id) || token.len() < 20 || !token.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
            return Err(bad());
        }
        let thread = u.query_pairs().find(|q| q.0 == "thread_id").map(|q| q.1.to_string()).filter(|t| snowflake(t));
        let http = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).timeout(Duration::from_secs(15)).build().map_err(|_| "Couldn't start a connection")?;
        Ok(Discord { http, api: "https://discord.com/api/v10".into(), id: id.to_string(), token: token.to_string(), thread })
    }
    /// The link in one standard form, for keeping.
    pub fn link(&self) -> String {
        format!("https://discord.com/api/webhooks/{}/{}{}", self.id, self.token, self.thread.as_ref().map(|t| format!("?thread_id={t}")).unwrap_or_default())
    }
    fn url(&self) -> String {
        format!("{}/webhooks/{}/{}", self.api, self.id, self.token)
    }
    fn no(code: u16, v: &Value) -> String {
        match code {
            401 | 403 | 404 => "Discord doesn't know that webhook anymore. Make a new one and paste its link in Orbyte.".into(),
            429 => "Discord is asking Orbyte to slow down. Try again in a minute.".into(),
            _ => format!("Discord said no ({code}): {}", v["message"].as_str().unwrap_or("no reason given")),
        }
    }
    /// Asks Discord whether the link works. Gives the webhook's name, and posts nothing.
    pub async fn check(&self) -> Result<String, String> {
        let r = self.http.get(self.url()).send().await.map_err(|_| "Couldn't reach Discord")?;
        let (ok, code) = (r.status().is_success(), r.status().as_u16());
        let v: Value = r.json().await.unwrap_or(Value::Null);
        if ok { Ok(v["name"].as_str().unwrap_or("Webhook").into()) } else { Err(Self::no(code, &v)) }
    }
    /// What Discord gets. Only the ping you picked can notify anyone, whatever a title says.
    fn message(text: &str, ping: &Ping) -> Value {
        let calm = text.trim().replace("@everyone", "@\u{200b}everyone").replace("@here", "@\u{200b}here");
        let (first, allow) = match ping {
            Ping::Nobody => (String::new(), json!({ "parse": [] })),
            Ping::Here => ("@here ".into(), json!({ "parse": ["everyone"] })),
            Ping::Everyone => ("@everyone ".into(), json!({ "parse": ["everyone"] })),
            Ping::Role(id) => (format!("<@&{id}> "), json!({ "parse": [], "roles": [id] })),
        };
        json!({ "content": format!("{first}{calm}").chars().take(2000).collect::<String>(), "allowed_mentions": allow })
    }
    /// `title` names the new post if the channel is a forum.
    pub async fn post(&self, text: &str, ping: &Ping, title: &str) -> Result<(), String> {
        let mut m = Self::message(text, ping);
        for forum in [false, true] {
            if forum {
                let t: String = title.trim().chars().take(100).collect();
                m["thread_name"] = json!(if t.is_empty() { "Live now".into() } else { t });
            }
            let mut q = vec![("wait", "true")];
            if let Some(t) = &self.thread {
                q.push(("thread_id", t));
            }
            let r = self.http.post(self.url()).query(&q).json(&m).send().await.map_err(|_| "Couldn't reach Discord")?;
            let (ok, code) = (r.status().is_success(), r.status().as_u16());
            if ok {
                return Ok(());
            }
            let v: Value = r.json().await.unwrap_or(Value::Null);
            if !forum && self.thread.is_none() && v["code"] == 220001 {
                continue; // a forum channel, where every message starts a post with a name
            }
            return Err(Self::no(code, &v));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    const HOOK: &str = "https://discord.com/api/webhooks/123456789012345678/abcDEF_ghi-jklMNOpqrSTUvwx";
    #[test]
    fn takes_only_real_discord_links() {
        assert_eq!(Discord::new(&format!("  {HOOK}/ ")).unwrap().link(), HOOK);
        assert_eq!(Discord::new(&HOOK.replace("discord.com/api", "canary.discord.com/api/v10")).unwrap().link(), HOOK);
        assert_eq!(Discord::new(&format!("{HOOK}?thread_id=223456789012345678&x=1")).unwrap().link(), format!("{HOOK}?thread_id=223456789012345678"));
        for bad in ["", "hello", "https://discord.gg/abc", "http://discord.com/api/webhooks/123456789012345678/abcDEF_ghi-jklMNOpqrSTUvwx", "https://discord.com.evil.io/api/webhooks/123456789012345678/abcDEF_ghi-jklMNOpqrSTUvwx", "https://a@evil.io/api/webhooks/123456789012345678/abcDEF_ghi-jklMNOpqrSTUvwx", "https://discord.com/api/webhooks/123456789012345678", "https://discord.com/api/webhooks/12/abcDEF_ghi-jklMNOpqrSTUvwx"] {
            assert!(Discord::new(bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn pings_only_who_you_picked() {
        let m = |t: &str, p: Ping| Discord::message(t, &p);
        let v = m("hi @everyone and @here", Ping::Nobody);
        assert!(!v["content"].as_str().unwrap().contains("@everyone") && !v["content"].as_str().unwrap().contains("@here"));
        assert_eq!(v["allowed_mentions"], json!({ "parse": [] }));
        assert_eq!(m("live", Ping::Here)["content"], "@here live");
        assert!(!m("@everyone win", Ping::Here)["content"].as_str().unwrap().contains("@everyone"));
        let r = Ping::new("role", " <@&223456789012345678> ").unwrap();
        assert_eq!(m("live", r), json!({ "content": "<@&223456789012345678> live", "allowed_mentions": { "parse": [], "roles": ["223456789012345678"] } }));
        assert!(Ping::new("role", "Subs").is_err());
        assert_eq!(m(&"é".repeat(3000), Ping::Everyone)["content"].as_str().unwrap().chars().count(), 2000);
    }
    #[tokio::test]
    async fn posts_to_channels_and_forums() {
        let (url, log) = site(|l, b| match l {
            l if l.starts_with("GET") => (200, json!({ "name": "Orbyte" })),
            _ if b.contains("thread_name") => (200, json!({ "id": "1" })),
            _ if b.contains("forum") => (400, json!({ "code": 220001, "message": "needs a thread" })),
            _ if b.contains("gone") => (404, json!({ "code": 10015, "message": "Unknown Webhook" })),
            _ => (200, json!({ "id": "1" })),
        })
        .await;
        let mut d = Discord::new(HOOK).unwrap();
        d.api = url;
        assert_eq!(d.check().await.unwrap(), "Orbyte");
        d.post("live", &Ping::Everyone, "Ranked").await.unwrap();
        d.post("forum", &Ping::Nobody, "Ranked").await.unwrap();
        let e = d.post("gone", &Ping::Nobody, "").await.unwrap_err();
        assert!(e.contains("Make a new one") && !e.contains("abcDEF"));
        let l = log.lock().unwrap();
        assert!(l[1].starts_with("POST /webhooks/123456789012345678/abcDEF_ghi-jklMNOpqrSTUvwx?wait=true") && l[1].contains("@everyone live"));
        assert!(l[3].contains("\"thread_name\":\"Ranked\""));
    }

    /// A YouTube that drops the connection in the middle, then says how much it has.
    #[tokio::test]
    async fn uploads_carry_on_after_a_dropout() {
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", l.local_addr().unwrap());
        let (got, asks) = (Arc::new(Mutex::new(Vec::<u8>::new())), Arc::new(Mutex::new(Vec::<String>::new())));
        let (g, a, u) = (got.clone(), asks.clone(), url.clone());
        tokio::spawn(async move {
            let mut puts = 0;
            while let Ok((mut s, _)) = l.accept().await {
                let mut b = vec![];
                let mut c = vec![0; 1 << 16];
                let (head, mut have) = loop {
                    let n = s.read(&mut c).await.unwrap_or(0);
                    b.extend_from_slice(&c[..n]);
                    if let Some(i) = b.windows(4).position(|w| w == b"\r\n\r\n") {
                        break (String::from_utf8_lossy(&b[..i]).to_lowercase(), b[i + 4..].to_vec());
                    }
                    if n == 0 { break (String::new(), vec![]) }
                };
                let get = |k: &str| head.lines().find_map(|l| l.strip_prefix(k)).map(|v| v.trim().to_string()).unwrap_or_default();
                let want: usize = get("content-length:").parse().unwrap_or(0);
                a.lock().unwrap().push(format!("{} {}", head.lines().next().unwrap_or(""), get("content-range:")));
                let post = head.starts_with("post");
                puts += !post as u32;
                // The second piece breaks off after a third of it, of which a part is kept.
                let stop = if puts == 2 && !post { want / 3 } else { want };
                while have.len() < stop {
                    let n = s.read(&mut c).await.unwrap_or(0);
                    if n == 0 { break }
                    have.extend_from_slice(&c[..n]);
                }
                if stop < want {
                    g.lock().unwrap().extend_from_slice(&have[..1 << 20]);
                    continue;
                }
                let r = if post {
                    format!("HTTP/1.1 200 OK\r\nlocation: {u}/up\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
                } else {
                    let mut g = g.lock().unwrap();
                    g.extend_from_slice(&have);
                    if g.len() == 20_000_000 {
                        let b = r#"{"id":"vid1","status":{"privacyStatus":"private"}}"#;
                        format!("HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{b}", b.len())
                    } else {
                        format!("HTTP/1.1 308 Resume Incomplete\r\nrange: bytes=0-{}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n", g.len() - 1)
                    }
                };
                let _ = s.write_all(r.as_bytes()).await;
            }
        });
        let data: Vec<u8> = (0..20_000_000u32).map(|i| (i * 7 >> 3) as u8).collect();
        let p = std::env::temp_dir().join(format!("orbyte-up-{}.mp4", std::process::id()));
        std::fs::write(&p, &data).unwrap();
        let u = Upload { http: reqwest::Client::new(), pass: "x".into(), to: url };
        let r = u.send(&p, "<Best> shot", "", "public", |_| true).await.unwrap();
        assert_eq!(r, ("vid1".into(), "private".into())); // what YouTube made of it, not what was asked
        assert!(*got.lock().unwrap() == data);
        let l = asks.lock().unwrap().clone();
        assert!(l.iter().any(|x| x.contains("bytes */20000000")), "{l:?}");
        let e = u.send(&p, "x", "", "public", |_| false).await.unwrap_err();
        assert_eq!(e, "Upload stopped");
        let _ = std::fs::remove_file(p);
    }

    type Log = Arc<Mutex<Vec<String>>>;
    /// A tiny site: `answer` gets "METHOD /path?query" and the body.
    async fn site(answer: impl Fn(&str, &str) -> (u16, Value) + Send + 'static) -> (String, Log) {
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let (url, log) = (format!("http://{}", l.local_addr().unwrap()), Log::default());
        let l2 = log.clone();
        tokio::spawn(async move {
            while let Ok((mut s, _)) = l.accept().await {
                let mut b = vec![];
                let (head, body) = loop {
                    let mut c = [0; 4096];
                    let n = s.read(&mut c).await.unwrap_or(0);
                    b.extend_from_slice(&c[..n]);
                    let t = String::from_utf8_lossy(&b).to_string();
                    if let Some((h, r)) = t.split_once("\r\n\r\n") {
                        let len = h.lines().find_map(|l| l.to_lowercase().strip_prefix("content-length: ").and_then(|v| v.parse::<usize>().ok())).unwrap_or(0);
                        if r.len() >= len {
                            break (h.to_string(), r.to_string());
                        }
                    }
                    if n == 0 {
                        break Default::default();
                    }
                };
                let line = head.lines().next().unwrap_or("").replace(" HTTP/1.1", "");
                l2.lock().unwrap().push(format!("{line} {body}"));
                let (code, v) = answer(&line, &body);
                let v = v.to_string();
                let _ = s.write_all(format!("HTTP/1.1 {code} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{v}", v.len()).as_bytes()).await;
            }
        });
        (url, log)
    }

    #[test]
    fn writes_dates_and_reads_addresses() {
        assert_eq!(rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339(1_709_210_096), "2024-02-29T12:34:56Z");
        assert_eq!(rfc3339(1_798_237_808), "2026-12-25T22:30:08Z");
        assert_eq!((unescape("a%2Fb+c%"), unescape("%2"), unescape("%41")), ("a/b c%".into(), "%2".into(), "A".into()));
    }

    #[tokio::test]
    async fn signs_in_to_youtube_and_goes_live() {
        let polls = Mutex::new(0);
        let (url, log) = site(move |line, body| {
            if line.starts_with("POST /device/code") {
                return (200, json!({ "device_code": "D", "user_code": "ABC-DEF", "verification_url": "https://www.google.com/device", "interval": 0, "expires_in": 60 }));
            }
            if line.starts_with("POST /token") {
                let mut n = polls.lock().unwrap();
                *n += 1;
                assert!(body.contains("client_secret=shh"));
                return if *n == 1 { (428, json!({ "error": "authorization_pending" })) } else { (200, json!({ "access_token": format!("T{n}"), "refresh_token": "R", "expires_in": 3600 })) };
            }
            (200, match line {
                l if l.starts_with("GET /channels") => json!({ "items": [{ "id": "UC1", "snippet": { "title": "Joe" } }] }),
                l if l.starts_with("GET /liveStreams") => json!({ "items": [{ "id": "old", "cdn": { "ingestionType": "dash" } }] }),
                l if l.starts_with("POST /liveStreams") => json!({ "id": "S1", "cdn": { "ingestionType": "rtmp", "resolution": "variable", "ingestionInfo": { "streamName": "key-1" } } }),
                l if l.starts_with("GET /liveBroadcasts") => json!({ "items": [] }),
                l if l.starts_with("POST /liveBroadcasts/bind") => json!({ "id": "B1" }),
                l if l.starts_with("POST /liveBroadcasts") => json!({ "id": "B1", "snippet": { "liveChatId": "C1" } }),
                _ => json!({}),
            })
        })
        .await;
        let mut y = YouTube::new(Login { app: App { id: "me".into(), secret: "shh".into() }, ..Default::default() });
        (y.auth, y.api) = (url.clone(), url);
        let c = y.code().await.unwrap();
        assert_eq!((c.user_code.as_str(), c.url.as_str()), ("ABC-DEF", "https://www.google.com/device"));
        y.finish(&c).await.unwrap();
        assert_eq!((y.login.name.as_str(), y.login.refresh.as_str()), ("Joe", "R"));
        y.prepare("Ranked <3 until 10", "public", "20").await.unwrap();
        y.say("hello").await.unwrap();
        y.login.expires_at = 0;
        y.say("again").await.unwrap(); // renews first
        assert_eq!(y.login.access, "T3");
        let l = log.lock().unwrap().join("\n");
        assert!(l.contains(r#""title":"Ranked 3 until 10""#) && l.contains(r#""privacyStatus":"public""#) && l.contains("bind?part=id%2CcontentDetails&id=B1&streamId=S1"), "{l}");
        assert!(l.contains(r#""liveChatId":"C1""#) && l.contains(r#""messageText":"again""#));
    }

    #[tokio::test]
    async fn signs_in_to_kick() {
        let (url, log) = site(|line, body| match line {
            l if l.starts_with("POST /oauth/token") => {
                assert!(body.contains("grant_type=refresh_token") || (body.contains("code=good%2Bcode") && body.contains("code_verifier=")), "{body}");
                (200, json!({ "access_token": "A", "refresh_token": if body.contains("refresh_token=R1") { "R2" } else { "R1" }, "expires_in": "7200" }))
            }
            l if l.starts_with("GET /channels") => (200, json!({ "data": [{ "broadcaster_user_id": 42, "slug": "joe", "stream": { "url": "rtmps://x.example/app", "key": "sk" } }] })),
            l if l.starts_with("POST /chat") && body.contains("bad") => (401, json!({ "message": "Unauthorized" })),
            _ => (200, json!({})),
        })
        .await;
        let mut k = Kick::new(Login { app: App { id: "id 1".into(), secret: "s".into() }, ..Default::default() });
        (k.auth, k.api) = (url.clone(), url);
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let back = l.local_addr().unwrap();
        // stands in for the browser: a stray request first, then the real answer
        k.sign_in_on(l, move |u| {
            assert!(u.contains("client_id=id%201&redirect_uri=http%3A%2F%2Flocalhost%3A7475%2Fkick&scope=user%3Aread%20"));
            let state = u.split("state=").nth(1).unwrap().to_string();
            tokio::spawn(async move {
                for p in ["/favicon.ico".to_string(), "/kick?code=evil&state=wrong".into(), format!("/kick?code=good%2Bcode&state={state}")] {
                    let mut s = tokio::net::TcpStream::connect(back).await.unwrap();
                    s.write_all(format!("GET {p} HTTP/1.1\r\n\r\n").as_bytes()).await.unwrap();
                    let mut v = vec![];
                    let _ = s.read_to_end(&mut v).await;
                }
            });
        })
        .await
        .unwrap();
        assert_eq!(k.channel().await.unwrap(), Some(("rtmps://x.example/app".into(), "sk".into())));
        assert!(k.login.name == "joe" && !k.renew().await.unwrap());
        k.login.expires_at = 0;
        assert!(k.renew().await.unwrap() && k.login.refresh == "R2");
        k.say("hi").await.unwrap();
        k.set_details("New", "15").await.unwrap();
        assert_eq!(k.say("bad").await.unwrap_err(), "Kick said no (401): Unauthorized");
        assert!(log.lock().unwrap().iter().any(|x| x.contains(r#""broadcaster_user_id":42"#)));
    }

    #[tokio::test]
    async fn signs_in_to_x_and_posts() {
        let (url, log) = site(|line, body| match line {
            l if l.starts_with("POST /oauth2/token") => {
                assert!(!body.contains("secret") && body.contains("client_id=cid"));
                (200, json!({ "access_token": "A", "refresh_token": "R2", "expires_in": 7200 }))
            }
            _ if body.contains("broke") => (402, json!({})),
            _ => (201, json!({ "data": { "id": "1" } })),
        })
        .await;
        let mut x = X::new(Login { app: App { id: "cid".into(), ..Default::default() }, ..Default::default() });
        x.api = url;
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let back = l.local_addr().unwrap();
        x.sign_in_on(l, move |u| {
            let state = u.split("state=").nth(1).unwrap().split('&').next().unwrap().to_string();
            tokio::spawn(async move {
                let mut s = tokio::net::TcpStream::connect(back).await.unwrap();
                s.write_all(format!("GET /x?state={state}&code=c HTTP/1.1\r\n\r\n").as_bytes()).await.unwrap();
            });
        })
        .await
        .unwrap();
        x.post("Live now! https://twitch.tv/me").await.unwrap();
        assert!(x.post("broke").await.unwrap_err().contains("credits"));
        x.login.expires_at = 0;
        assert!(x.renew().await.unwrap() && x.login.refresh == "R2");
        assert!(log.lock().unwrap().iter().any(|l| l.contains(r#"POST /tweets {"text":"Live now! https://twitch.tv/me"}"#)));
    }

    #[tokio::test]
    async fn changes_title_and_game() {
        let (url, log) = site(|line, _| match line {
            l if l.starts_with("GET /categories?limit=20&name=Counter-Strike") => (200, json!({ "data": [{ "id": 7, "name": "Counter-Strike 2", "thumbnail": "https://files.kick.com/a.webp" }] })),
            l if l.starts_with("GET /categories?q=") => (410, json!({ "message": "gone" })),
            l if l.starts_with("GET /categories") => (500, json!({})),
            l if l.starts_with("GET /liveBroadcasts") => (200, json!({ "items": [{ "id": "B", "snippet": { "title": "old", "description": "keep", "scheduledStartTime": "2026-01-01T00:00:00Z" } }] })),
            _ => (200, json!({})),
        })
        .await;
        let far = || Login { access: "A".into(), expires_at: now() + 9999, ..Default::default() };
        let mut k = Kick::new(far());
        k.api = url.clone();
        let l = k.games("Counter-Strike").await.unwrap(); // the older search being gone is fine
        assert_eq!(crate::games::best("Counter-Strike", &l).unwrap().id, "7");
        assert!(k.games("Other").await.is_err());
        k.set_details("Hi", "7").await.unwrap();
        k.set_details("", "7").await.unwrap();
        k.set_details("", "").await.unwrap(); // nothing to send
        let mut y = YouTube::new(far());
        y.api = url;
        assert!(y.set_details("New <b>", "20").await.unwrap());
        let log = log.lock().unwrap().join("\n");
        assert_eq!(log.matches("PATCH /channels").count(), 2);
        assert!(log.contains(r#"PATCH /channels {"category_id":7,"stream_title":"Hi"}"#) && log.contains(r#"PATCH /channels {"category_id":7}"#), "{log}");
        assert!(log.contains(r#""categoryId":"20""#) && log.contains(r#""description":"keep""#) && log.contains(r#""title":"New b""#), "{log}");
    }
}
