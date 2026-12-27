//! Twitch (from obs-mod-bot, MIT). Sign-in with the Device Code flow: no web server and no client secret.
//! Orbyte shows a short code and a link; the streamer (or a mod) approves on twitch.tv.
//! https://dev.twitch.tv/docs/authentication/getting-tokens-oauth/#device-code-grant-flow

use serde::{Deserialize, Serialize};
use crate::games::Game;
use serde_json::{Value, json};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const ID: &str = "https://id.twitch.tv/oauth2";

/// Bump when `SCOPES` gains a permission.
pub const SCOPE_VERSION: u32 = 3;

/// Stream key and title, chat, chat moderation, and reading who followed, subscribed, cheered or
/// used channel points. Nothing else.
pub const SCOPES: &str = "channel:read:stream_key channel:manage:broadcast user:read:chat user:write:chat moderator:manage:banned_users moderator:manage:chat_messages moderator:read:followers channel:read:subscriptions bits:read channel:read:redemptions moderator:manage:chat_settings moderator:manage:announcements moderator:manage:shoutouts moderator:manage:warnings";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tokens {
    /// Which version of `SCOPES` this sign-in was made with. Older sign-ins lack newer
    /// permissions and the dock asks to sign in again.
    #[serde(default)]
    pub scope_version: u32,
    pub access_token: String,
    pub refresh_token: String,
    /// Unix seconds.
    pub expires_at: u64,
    pub user_id: String,
    pub login: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    pub interval: u64,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    refresh_token: String,
    expires_in: u64,
}

#[derive(Deserialize)]
struct Validate {
    login: String,
    user_id: String,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub async fn start_device(http: &reqwest::Client, client_id: &str) -> Result<DeviceCode, String> {
    let resp = http
        .post(format!("{ID}/device"))
        .form(&[("client_id", client_id), ("scopes", SCOPES)])
        .send()
        .await
        .map_err(|e| format!("could not reach Twitch: {e}"))?;
    if !resp.status().is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("Twitch refused the sign-in request: {body}"));
    }
    resp.json().await.map_err(|e| e.to_string())
}

/// Polls until the user approves, the code expires, or they deny it.
pub async fn finish_device(
    http: &reqwest::Client,
    client_id: &str,
    code: &DeviceCode,
) -> Result<Tokens, String> {
    let deadline = now() + code.expires_in;
    let mut interval = code.interval.max(1);
    while now() < deadline {
        tokio::time::sleep(Duration::from_secs(interval)).await;
        let resp = http
            .post(format!("{ID}/token"))
            .form(&[
                ("client_id", client_id),
                ("scopes", SCOPES),
                ("device_code", code.device_code.as_str()),
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ])
            .send()
            .await
            .map_err(|e| format!("could not reach Twitch: {e}"))?;
        if resp.status().is_success() {
            let t: TokenResponse = resp.json().await.map_err(|e| e.to_string())?;
            return with_identity(http, t).await;
        }
        let body = resp.text().await.unwrap_or_default();
        if body.contains("authorization_pending") {
            continue;
        }
        if body.contains("slow_down") {
            interval += 5;
            continue;
        }
        return Err(if body.contains("access_denied") {
            "Sign-in was cancelled on Twitch.".into()
        } else {
            format!("Sign-in failed: {body}")
        });
    }
    Err("The sign-in code expired. Click Sign in to get a new one.".into())
}

/// Public clients refresh with just the client id. Twitch rotates the refresh token.
pub async fn refresh(
    http: &reqwest::Client,
    client_id: &str,
    old: &Tokens,
) -> Result<Tokens, String> {
    let resp = http
        .post(format!("{ID}/token"))
        .form(&[
            ("client_id", client_id),
            ("grant_type", "refresh_token"),
            ("refresh_token", old.refresh_token.as_str()),
        ])
        .send()
        .await
        .map_err(|e| format!("could not reach Twitch: {e}"))?;
    if !resp.status().is_success() {
        return Err("Twitch sign-in expired, please sign in again.".into());
    }
    let t: TokenResponse = resp.json().await.map_err(|e| e.to_string())?;
    // A refresh keeps the permissions of the original sign-in.
    let mut fresh = with_identity(http, t).await?;
    fresh.scope_version = old.scope_version;
    Ok(fresh)
}

async fn with_identity(http: &reqwest::Client, t: TokenResponse) -> Result<Tokens, String> {
    let v: Validate = http
        .get(format!("{ID}/validate"))
        .header("Authorization", format!("OAuth {}", t.access_token))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    Ok(Tokens {
        scope_version: SCOPE_VERSION,
        access_token: t.access_token,
        refresh_token: t.refresh_token,
        expires_at: now() + t.expires_in,
        user_id: v.user_id,
        login: v.login,
    })
}

impl Tokens {
    /// True if the access token expires within five minutes.
    pub fn stale(&self) -> bool {
        now() + 300 >= self.expires_at
    }
}

pub const API: &str = "https://api.twitch.tv/helix";

/// A signed-in Twitch account.
pub struct Twitch {
    pub http: reqwest::Client,
    pub client_id: String,
    pub tokens: Tokens,
    /// Twitch's address. Tests point it elsewhere.
    pub api: String,
}

impl Twitch {
    pub fn new(http: reqwest::Client, client_id: String, tokens: Tokens) -> Twitch {
        Twitch { http, client_id, tokens, api: API.into() }
    }
    /// Ask for one kind of event on an open EventSub connection.
    pub async fn subscribe(&self, kind: &str, version: &str, condition: Value, session: &str) -> Result<(), String> {
        let body = json!({ "type": kind, "version": version, "condition": condition, "transport": { "method": "websocket", "session_id": session } });
        self.call(reqwest::Method::POST, "/eventsub/subscriptions", &[], Some(body)).await.map(drop)
    }
    /// Renews the sign-in if it's about to run out. Returns true if the tokens changed.
    pub async fn renew(&mut self) -> Result<bool, String> {
        if !self.tokens.stale() {
            return Ok(false);
        }
        self.tokens = refresh(&self.http, &self.client_id, &self.tokens).await?;
        Ok(true)
    }

    async fn call(&self, method: reqwest::Method, path: &str, query: &[(&str, &str)], body: Option<Value>) -> Result<Value, String> {
        let mut r = self.http.request(method, format!("{}{path}", self.api)).query(query).bearer_auth(&self.tokens.access_token).header("Client-Id", &self.client_id);
        if let Some(b) = body {
            r = r.json(&b);
        }
        let resp = r.send().await.map_err(|e| format!("Could not reach Twitch: {}", e.without_url()))?;
        let (ok, code) = (resp.status().is_success(), resp.status());
        let v: Value = serde_json::from_str(&resp.text().await.unwrap_or_default()).unwrap_or(Value::Null);
        if ok { Ok(v) } else { Err(format!("Twitch said no ({code}): {}", v["message"].as_str().unwrap_or("no reason given"))) }
    }

    pub async fn stream_key(&self) -> Result<String, String> {
        let v = self.call(reqwest::Method::GET, "/streams/key", &[("broadcaster_id", &self.tokens.user_id)], None).await?;
        v["data"][0]["stream_key"].as_str().map(str::to_string).ok_or("Twitch didn't return a stream key".into())
    }
    /// Title, category or both. What's empty stays as it is.
    pub async fn set_details(&self, title: &str, game: &str) -> Result<(), String> {
        let mut b = serde_json::Map::new();
        if !title.trim().is_empty() {
            b.insert("title".into(), json!(title.chars().take(140).collect::<String>()));
        }
        if !game.is_empty() {
            b.insert("game_id".into(), json!(game));
        }
        if b.is_empty() {
            return Ok(());
        }
        self.call(reqwest::Method::PATCH, "/channels", &[("broadcaster_id", &self.tokens.user_id)], Some(Value::Object(b))).await.map(drop)
    }
    pub async fn say(&self, text: &str) -> Result<(), String> {
        let id = &self.tokens.user_id;
        let v = self.call(reqwest::Method::POST, "/chat/messages", &[], Some(json!({ "broadcaster_id": id, "sender_id": id, "message": text }))).await?;
        match v["data"][0]["drop_reason"]["message"].as_str() {
            Some(why) => Err(format!("Twitch didn't send that: {why}")),
            None => Ok(()),
        }
    }
    /// A marker where the stream is right now, for the Highlighter and Video Producer. Twitch needs the
    /// channel to be live and storing past broadcasts.
    pub async fn marker(&self, note: &str) -> Result<(), String> {
        let note: String = note.chars().take(140).collect();
        self.call(reqwest::Method::POST, "/streams/markers", &[], Some(json!({ "user_id": self.tokens.user_id, "description": note }))).await.map(drop)
    }
    pub async fn delete(&self, message: &str) -> Result<(), String> {
        let id = &self.tokens.user_id;
        self.call(reqwest::Method::DELETE, "/moderation/chat", &[("broadcaster_id", id), ("moderator_id", id), ("message_id", message)], None).await.map(drop)
    }
    pub async fn clear(&self) -> Result<(), String> {
        let id = &self.tokens.user_id;
        self.call(reqwest::Method::DELETE, "/moderation/chat", &[("broadcaster_id", id), ("moderator_id", id)], None).await.map(drop)
    }
    /// Slow, followers-only, subs-only and emote-only. With no changes, just reads them.
    pub async fn modes(&self, change: Option<Value>) -> Result<Value, String> {
        let id = &self.tokens.user_id;
        let m = if change.is_some() { reqwest::Method::PATCH } else { reqwest::Method::GET };
        let v = self.call(m, "/chat/settings", &[("broadcaster_id", id), ("moderator_id", id)], change).await?;
        Ok(v["data"][0].clone())
    }
    pub async fn announce(&self, text: &str) -> Result<(), String> {
        let id = &self.tokens.user_id;
        self.call(reqwest::Method::POST, "/chat/announcements", &[("broadcaster_id", id), ("moderator_id", id)], Some(json!({ "message": text, "color": "primary" }))).await.map(drop)
    }
    pub async fn shout(&self, user: &str) -> Result<(), String> {
        let id = &self.tokens.user_id;
        self.call(reqwest::Method::POST, "/chat/shoutouts", &[("from_broadcaster_id", id), ("to_broadcaster_id", user), ("moderator_id", id)], None).await.map(drop)
    }
    pub async fn warn(&self, user: &str, why: &str) -> Result<(), String> {
        let id = &self.tokens.user_id;
        self.call(reqwest::Method::POST, "/moderation/warnings", &[("broadcaster_id", id), ("moderator_id", id)], Some(json!({ "data": { "user_id": user, "reason": why } }))).await.map(drop)
    }
    /// What a moderator wants to know about someone: how old the account is and when they followed.
    pub async fn person(&self, user: &str) -> Result<Value, String> {
        let u = self.call(reqwest::Method::GET, "/users", &[("id", user)], None).await?;
        let f = self.call(reqwest::Method::GET, "/channels/followers", &[("broadcaster_id", &self.tokens.user_id), ("user_id", user)], None).await.unwrap_or(Value::Null);
        Ok(json!({ "id": user, "created": u["data"][0]["created_at"], "name": u["data"][0]["display_name"], "followed": f["data"][0]["followed_at"] }))
    }
    pub async fn emotes(&self) -> Vec<crate::emotes::Emote> {
        let id = &self.tokens.user_id;
        let mut o = vec![];
        for (p, q) in [("/chat/emotes/global", vec![]), ("/chat/emotes", vec![("broadcaster_id", id.as_str())])] {
            o.extend(self.call(reqwest::Method::GET, p, &q, None).await.map(|v| crate::emotes::twitch(&v)).unwrap_or_default());
        }
        o
    }
    /// Badge pictures as "name/version", the channel's own ones first in line.
    pub async fn badges(&self) -> std::collections::HashMap<String, (String, String)> {
        let id = &self.tokens.user_id;
        let mut o = std::collections::HashMap::new();
        for (p, q) in [("/chat/badges/global", vec![]), ("/chat/badges", vec![("broadcaster_id", id.as_str())])] {
            o.extend(self.call(reqwest::Method::GET, p, &q, None).await.map(|v| crate::emotes::badges(&v)).unwrap_or_default());
        }
        o
    }
    /// Viewers, followers, title and category.
    pub async fn info(&self) -> Result<Value, String> {
        let id = &self.tokens.user_id;
        let s = self.call(reqwest::Method::GET, "/streams", &[("user_id", id)], None).await?;
        let c = self.call(reqwest::Method::GET, "/channels", &[("broadcaster_id", id)], None).await?;
        let f = self.call(reqwest::Method::GET, "/channels/followers", &[("broadcaster_id", id), ("first", "1")], None).await.unwrap_or(Value::Null);
        let (s, c) = (&s["data"][0], &c["data"][0]);
        Ok(json!({ "site": "twitch", "live": !s.is_null(), "viewers": s["viewer_count"], "since": s["started_at"], "title": c["title"], "category": c["game_name"], "followers": f["total"] }))
    }
    pub async fn games(&self, q: &str) -> Result<Vec<Game>, String> {
        let v = self.call(reqwest::Method::GET, "/search/categories", &[("query", q), ("first", "20")], None).await?;
        let s = |v: &Value| v.as_str().unwrap_or("").to_string();
        Ok(v["data"].as_array().into_iter().flatten().map(|c| Game { id: s(&c["id"]), name: s(&c["name"]), art: s(&c["box_art_url"]).replace("52x72", "104x144") }).filter(|g| !g.id.is_empty()).collect())
    }
    /// Times out for `seconds`, or bans when that's None.
    pub async fn ban(&self, user: &str, seconds: Option<u32>) -> Result<(), String> {
        let id = &self.tokens.user_id;
        let mut data = json!({ "user_id": user });
        if let Some(s) = seconds {
            data["duration"] = json!(s);
        }
        self.call(reqwest::Method::POST, "/moderation/bans", &[("broadcaster_id", id), ("moderator_id", id)], Some(json!({ "data": data }))).await.map(drop)
    }
    pub async fn unban(&self, user: &str) -> Result<(), String> {
        let id = &self.tokens.user_id;
        self.call(reqwest::Method::DELETE, "/moderation/bans", &[("broadcaster_id", id), ("moderator_id", id), ("user_id", user)], None).await.map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[tokio::test]
    async fn asks_for_a_marker() {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let tokens = Tokens { scope_version: SCOPE_VERSION, access_token: "a".into(), refresh_token: "r".into(), expires_at: u64::MAX, user_id: "42".into(), login: "me".into() };
        let mut t = Twitch::new(reqwest::Client::new(), "id".into(), tokens);
        t.api = format!("http://{}", l.local_addr().unwrap());
        let site = tokio::spawn(async move {
            let (mut c, _) = l.accept().await.unwrap();
            let (mut got, mut b) = (String::new(), [0; 4096]);
            while !got.ends_with('}') {
                let n = c.read(&mut b).await.unwrap();
                got.push_str(&String::from_utf8_lossy(&b[..n]));
            }
            c.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 28\r\nConnection: close\r\n\r\n{\"message\":\"no VOD to mark\"}").await.unwrap();
            got
        });
        let e = t.marker(&"x".repeat(150)).await.unwrap_err();
        assert!(e.contains("no VOD to mark"), "{e}");
        let got = site.await.unwrap();
        assert!(got.starts_with("POST /streams/markers "), "{got}");
        let body: Value = serde_json::from_str(got.split("\r\n\r\n").nth(1).unwrap()).unwrap();
        assert_eq!(body, json!({ "user_id": "42", "description": "x".repeat(140) }));
    }
}
