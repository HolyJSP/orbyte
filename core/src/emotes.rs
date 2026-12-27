//! Emotes from 7TV, BetterTTV and FrankerFaceZ, plus Twitch's own. Lists come from their public
//! addresses; the pictures are loaded by the interface, only from the sites below.
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Emote {
    /// The word people type.
    pub n: String,
    pub u: String,
    /// Where it's from: 7TV, BTTV, FFZ or Twitch.
    pub s: &'static str,
    /// Drawn on top of the emote before it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub z: bool,
}

pub struct From {
    pub seven: String,
    pub bttv: String,
    pub ffz: String,
}
impl Default for From {
    fn default() -> Self {
        From { seven: "https://7tv.io/v3".into(), bttv: "https://api.betterttv.net/3/cached".into(), ffz: "https://api.frankerfacez.com/v1".into() }
    }
}
const PICTURES: [&str; 4] = ["https://cdn.7tv.app/", "https://cdn.betterttv.net/", "https://cdn.frankerfacez.com/", "https://static-cdn.jtvnw.net/"];

fn add(out: &mut Vec<Emote>, name: Option<&str>, url: String, s: &'static str, z: bool) {
    let Some(n) = name.filter(|n| !n.is_empty() && n.len() < 100 && !n.contains(char::is_whitespace)) else { return };
    if PICTURES.iter().any(|p| url.starts_with(p)) && !url.contains(['"', '\'', '<', '>', ' ']) {
        out.push(Emote { n: n.into(), u: url, s, z });
    }
}
fn list(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

pub fn seven(set: &Value) -> Vec<Emote> {
    let mut o = vec![];
    for e in list(&set["emotes"]) {
        let host = e["data"]["host"]["url"].as_str().unwrap_or("");
        add(&mut o, e["name"].as_str(), format!("https:{host}/2x.webp"), "7TV", e["flags"].as_u64().unwrap_or(0) & 1 == 1);
    }
    o
}
pub fn bttv(v: &Value) -> Vec<Emote> {
    let mut o = vec![];
    for e in list(v).chain(list(&v["channelEmotes"])).chain(list(&v["sharedEmotes"])) {
        let id = e["id"].as_str().unwrap_or("");
        add(&mut o, e["code"].as_str(), format!("https://cdn.betterttv.net/emote/{id}/2x"), "BTTV", false);
    }
    o
}
pub fn ffz(v: &Value) -> Vec<Emote> {
    let mut o = vec![];
    let keep: Vec<String> = list(&v["default_sets"]).map(|n| n.to_string()).collect();
    for (id, set) in v["sets"].as_object().into_iter().flatten() {
        if !keep.is_empty() && !keep.contains(id) {
            continue; // global answers also list sets only some people have
        }
        for e in list(&set["emoticons"]) {
            let u = e["urls"]["2"].as_str().or(e["urls"]["1"].as_str()).unwrap_or("");
            let u = if u.starts_with("//") { format!("https:{u}") } else { u.into() };
            add(&mut o, e["name"].as_str(), u, "FFZ", false);
        }
    }
    o
}
pub fn twitch(v: &Value) -> Vec<Emote> {
    let mut o = vec![];
    for e in list(&v["data"]) {
        let id = e["id"].as_str().unwrap_or("");
        add(&mut o, e["name"].as_str(), format!("https://static-cdn.jtvnw.net/emoticons/v2/{id}/default/dark/2.0"), "Twitch", false);
    }
    o
}

/// Twitch's badges: "subscriber/12" to its picture and name. Only pictures from Twitch's own address count.
pub fn badges(v: &Value) -> HashMap<String, (String, String)> {
    let mut o = HashMap::new();
    for s in list(&v["data"]) {
        for b in list(&s["versions"]) {
            let t = |v: &Value| v.as_str().unwrap_or("").to_string();
            let u = t(&b["image_url_2x"]);
            if u.starts_with("https://static-cdn.jtvnw.net/badges/") {
                o.insert(format!("{}/{}", t(&s["set_id"]), t(&b["id"])), (u, t(&b["title"])));
            }
        }
    }
    o
}

/// Everything for one Twitch channel. A site that doesn't answer is left out. A channel's own
/// emotes win over global ones with the same name.
pub async fn load(http: &reqwest::Client, from: &From, channel: &str, mine: Vec<Emote>) -> Vec<Emote> {
    let get = |u: String| async move {
        let r = http.get(u).timeout(std::time::Duration::from_secs(10)).send().await.ok()?;
        if !r.status().is_success() {
            return None;
        }
        r.json::<Value>().await.ok()
    };
    let (a, b, c, d, e, f) = tokio::join!(
        get(format!("{}/emote-sets/global", from.seven)),
        get(format!("{}/emotes/global", from.bttv)),
        get(format!("{}/set/global", from.ffz)),
        get(format!("{}/users/twitch/{channel}", from.seven)),
        get(format!("{}/users/twitch/{channel}", from.bttv)),
        get(format!("{}/room/id/{channel}", from.ffz)),
    );
    let n = Value::Null;
    let (a, b, c, d, e, f) = (a.unwrap_or(n.clone()), b.unwrap_or(n.clone()), c.unwrap_or(n.clone()), d.unwrap_or(n.clone()), e.unwrap_or(n.clone()), f.unwrap_or(n));
    let mut at: HashMap<String, usize> = HashMap::new();
    let mut out: Vec<Emote> = vec![];
    for x in [mine, ffz(&c), bttv(&b), seven(&a), ffz(&f), bttv(&e), seven(&d["emote_set"])].into_iter().flatten() {
        match at.get(&x.n) {
            Some(&i) => out[i] = x,
            None => {
                at.insert(x.n.clone(), out.len());
                out.push(x);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn reads_every_site_and_refuses_strange_addresses() {
        let s = seven(&json!({ "emotes": [{ "name": "catJAM", "flags": 0, "data": { "host": { "url": "//cdn.7tv.app/emote/60ae" } } }, { "name": "RainTime", "flags": 1, "data": { "host": { "url": "//cdn.7tv.app/emote/01FC" } } }, { "name": "bad", "data": { "host": { "url": "//evil.example/x" } } }, { "name": "has space", "data": { "host": { "url": "//cdn.7tv.app/emote/1" } } }] }));
        assert_eq!(s.len(), 2);
        assert_eq!((s[0].u.as_str(), s[1].z), ("https://cdn.7tv.app/emote/60ae/2x.webp", true));
        assert_eq!(bttv(&json!({ "channelEmotes": [{ "id": "a1", "code": "KEKW" }], "sharedEmotes": [{ "id": "b2", "code": "Clap" }] })).len(), 2);
        assert_eq!(bttv(&json!([{ "id": "g", "code": ":tf:" }]))[0].u, "https://cdn.betterttv.net/emote/g/2x");
        let f = ffz(&json!({ "default_sets": [3], "sets": { "3": { "emoticons": [{ "name": "ZrehplaR", "urls": { "1": "//cdn.frankerfacez.com/emote/9/1" } }] }, "4": { "emoticons": [{ "name": "Hidden", "urls": { "1": "https://cdn.frankerfacez.com/emote/8/1" } }] } } }));
        assert_eq!((f.len(), f[0].u.as_str()), (1, "https://cdn.frankerfacez.com/emote/9/1"));
        assert!(seven(&Value::Null).is_empty());
        let b = badges(&json!({ "data": [{ "set_id": "subscriber", "versions": [{ "id": "12", "title": "1-Year Subscriber", "image_url_2x": "https://static-cdn.jtvnw.net/badges/v1/a/2" }, { "id": "0", "image_url_2x": "https://evil.example/x" }] }] }));
        assert_eq!((b.len(), b["subscriber/12"].1.as_str()), (1, "1-Year Subscriber"));
    }
}
