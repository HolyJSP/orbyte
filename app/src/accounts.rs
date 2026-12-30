//! Stream keys and sign-ins. Anything secret lives in Windows Credential Manager, never in a
//! file, and is never sent to the interface.
use orbyte_core::config::Destination;
use orbyte_core::sites::Login;
use orbyte_core::twitch::Tokens;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Accounts {
    /// Your Twitch app's Client ID (not a secret).
    pub client_id: String,
    pub login: String,
    pub sites: Vec<Site>,
    /// Kick's number for your chat, and the YouTube channel whose chat to read.
    pub kick_room: Option<u64>,
    /// Your own sub badges on Kick: months and picture. None when the page was never read for them.
    pub kick_badges: Option<Vec<(u32, String)>>,
    pub youtube: String,
    /// Who can see a YouTube stream that Orbyte sets up: public, unlisted or private.
    pub youtube_privacy: String,
    /// Names shown for the YouTube and Kick sign-ins.
    pub youtube_name: String,
    pub kick_name: String,
    /// The Discord webhook's own name. Its link is a secret.
    pub discord_name: String,
    // From 0.2, turned into sites when loaded.
    #[serde(skip_serializing)]
    other_url: String,
    #[serde(skip_serializing)]
    vertical_url: String,
}

/// One place to stream to. Its key is stored under `id` in Credential Manager.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Site {
    pub id: String,
    /// twitch, youtube, kick, tiktok, x, facebook or custom
    pub kind: String,
    pub name: String,
    pub url: String,
    /// "l" for the landscape picture, "v" for the vertical one.
    pub pic: String,
}

/// Sites whose server never changes. The others give you a server with the key.
fn server(kind: &str) -> &'static str {
    match kind {
        "twitch" => "rtmps://live.twitch.tv/app",
        "youtube" => "rtmps://a.rtmps.youtube.com/live2",
        "facebook" => "rtmps://live-api-s.facebook.com:443/rtmp",
        _ => "",
    }
}

/// The profile in use. Its sign-ins and keys have names of their own in Credential Manager.
static PROFILE: std::sync::RwLock<String> = std::sync::RwLock::new(String::new());
pub fn profile() -> String {
    let p = PROFILE.read().unwrap().clone();
    if p.is_empty() { "main".into() } else { p }
}
pub fn use_profile(id: &str) {
    *PROFILE.write().unwrap() = id.into();
}
/// The first profile keeps the names used before there were profiles. The remote's code is shared.
fn slot_name(profile: &str, slot: &str) -> String {
    if profile == "main" || slot == "remote" { slot.into() } else { format!("{profile}/{slot}") }
}
/// Removes every sign-in and key of a profile that's being deleted.
pub fn forget(profile: &str, a: &Accounts) {
    let fixed = ["twitch-signin", "youtube-signin", "kick-signin", "x-signin", "discord-webhook", "youtube-api", "streamelements", "twitch", "youtube"];
    for slot in fixed.into_iter().chain(a.sites.iter().map(|s| s.id.as_str())).filter(|s| *s != "remote") {
        if let Ok(e) = keyring::Entry::new("Orbyte", &slot_name(profile, slot)) {
            let _ = e.delete_credential();
        }
    }
}
fn entry(slot: &str) -> Option<keyring::Entry> {
    keyring::Entry::new("Orbyte", &slot_name(&profile(), slot)).ok()
}
pub fn secret(slot: &str) -> Option<String> {
    entry(slot)?.get_password().ok().filter(|s| !s.is_empty())
}
pub fn set_secret(slot: &str, v: &str) -> Result<(), String> {
    let e = entry(slot).ok_or("Windows Credential Manager isn't available")?;
    if v.is_empty() {
        let _ = e.delete_credential();
        return Ok(());
    }
    e.set_password(v).map_err(|e| format!("Couldn't save it: {e}"))
}
pub fn tokens() -> Option<Tokens> {
    serde_json::from_str(&secret("twitch-signin")?).ok()
}
pub fn set_tokens(t: Option<&Tokens>) -> Result<(), String> {
    set_secret("twitch-signin", &t.map(|t| serde_json::to_string(t).unwrap_or_default()).unwrap_or_default())
}

/// YouTube and Kick sign-ins.
pub fn login(slot: &str) -> Option<Login> {
    serde_json::from_str(&secret(slot)?).ok()
}
pub fn set_login(slot: &str, l: Option<&Login>) -> Result<(), String> {
    set_secret(slot, &l.map(|l| serde_json::to_string(l).unwrap_or_default()).unwrap_or_default())
}

impl Accounts {
    /// Twitch and YouTube are always listed, and older settings are carried over.
    pub fn ready(mut self) -> Accounts {
        for (n, (id, name)) in [("twitch", "Twitch"), ("youtube", "YouTube")].into_iter().enumerate() {
            if !self.sites.iter().any(|s| s.id == id) {
                self.sites.insert(n.min(self.sites.len()), Site { id: id.into(), kind: id.into(), name: name.into(), url: server(id).into(), pic: "l".into() });
            }
        }
        for (id, name, url, pic) in [("other", "Other site", self.other_url.clone(), "l"), ("vertical", "Vertical stream", self.vertical_url.clone(), "v")] {
            if !url.is_empty() && !self.sites.iter().any(|s| s.id == id) {
                self.sites.push(Site { id: id.into(), kind: "custom".into(), name: name.into(), url, pic: pic.into() });
            }
        }
        self
    }

    /// What the interface may know: which keys exist, not the keys.
    pub fn public(&self) -> Value {
        let sites: Vec<Value> = self.sites.iter().map(|s| json!({ "id": s.id, "kind": s.kind, "name": s.name, "url": s.url, "pic": s.pic, "has": secret(&s.id).is_some() })).collect();
        json!({ "clientId": self.client_id, "login": self.login, "signin": secret("twitch-signin").is_some(), "stale": tokens().is_some_and(|t| t.scope_version < orbyte_core::twitch::SCOPE_VERSION),
            "ytSign": secret("youtube-signin").is_some(), "ytName": self.youtube_name, "ytPrivacy": if self.youtube_privacy.is_empty() { "unlisted" } else { &self.youtube_privacy },
            "kickSign": secret("kick-signin").is_some(), "kickName": self.kick_name, "xSign": secret("x-signin").is_some(), "discord": secret("discord-webhook").is_some(), "discordName": self.discord_name,
            "kick": self.kick_room, "kickBadges": self.kick_badges, "youtube": self.youtube, "hasYoutube": secret("youtube-api").is_some(), "hasStreamelements": secret("streamelements").is_some(), "sites": sites })
    }

    /// Add or change a site. Fields left out stay as they are. Returns its id.
    pub fn save_site(&mut self, v: &Value) -> Result<String, String> {
        let text = |k: &str| v[k].as_str().map(|s| s.trim().to_string());
        let id = text("id").unwrap_or_default();
        let at = match self.sites.iter().position(|s| s.id == id) {
            Some(i) => i,
            None => {
                let kind = text("kind").unwrap_or_default();
                if !["twitch", "youtube", "kick", "tiktok", "x", "facebook", "custom"].contains(&kind.as_str()) {
                    return Err("Unknown site".into());
                }
                let id = (1..).map(|n| if n == 1 { kind.clone() } else { format!("{kind}{n}") }).find(|id| !self.sites.iter().any(|s| s.id == *id)).unwrap();
                self.sites.push(Site { id, url: server(&kind).into(), name: kind.clone(), kind, pic: "l".into() });
                self.sites.len() - 1
            }
        };
        if let Some(u) = text("url") {
            if !u.is_empty() && orbyte_core::rtmp::client::parse_url(&u, "x").is_err() {
                return Err("The server address needs to start with rtmp:// or rtmps://".into());
            }
            self.sites[at].url = u;
        }
        let s = &mut self.sites[at];
        if let Some(n) = text("name").filter(|n| !n.is_empty()) {
            s.name = n.chars().take(30).collect();
        }
        if let Some(p) = text("pic").filter(|p| p == "l" || p == "v") {
            s.pic = p;
        }
        if let Some(k) = text("key") {
            set_secret(&s.id, &k)?;
        }
        Ok(s.id.clone())
    }
    pub fn remove_site(&mut self, id: &str) -> Result<(), String> {
        set_secret(id, "")?;
        self.sites.retain(|s| s.id != id || id == "twitch" || id == "youtube");
        Ok(())
    }

    /// Destinations for the landscape and vertical pictures. `on` lists the site ids switched on.
    /// `vod` sends Twitch the separate VOD sound.
    pub fn destinations(&self, on: &[String], vod: bool) -> [Vec<Destination>; 2] {
        ["l", "v"].map(|pic| {
            let want = self.sites.iter().filter(|s| s.pic == pic && !s.url.is_empty() && on.contains(&s.id));
            want.filter_map(|s| secret(&s.id).map(|key| Destination { name: s.name.clone(), url: s.url.clone(), key, enabled: true, vod: vod && s.kind == "twitch", modern: s.kind == "youtube" })).collect()
        })
    }
}
