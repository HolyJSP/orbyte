//! Chat filters: links, all caps, long messages and repeats. The page has the same rules, and `tests/standin.py`
//! checks that both say the same.
use serde_json::Value;

/// Endings that make "name.ending" a web address even without https:// or a slash.
const TLDS: &str = "com net org gg tv io co ly be xyz info app dev link shop store online site live us uk ca de ru eu fr nl pl br in cc ws pro club top vip fun win bet casino stream games game media news blog tech cloud page art wiki biz mobi tk ml ga cf gq su";

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Guard {
    pub links: bool,
    pub caps: bool,
    pub long: bool,
    pub repeat: bool,
    /// The rank that's never filtered: 1 subs, 2 VIPs, 3 mods.
    pub free: u64,
    /// Seconds of timeout, or 0 to only remove the message.
    pub act: u64,
    pub max: usize,
    pub allow: Vec<String>,
}
impl Guard {
    pub fn read(v: &Value) -> Guard {
        let on = |k: &str| v[k] == true;
        Guard {
            links: on("links"),
            caps: on("caps"),
            long: on("long"),
            repeat: on("repeat"),
            free: v["free"].as_u64().unwrap_or(2),
            act: v["act"].as_u64().unwrap_or(0),
            max: v["max"].as_u64().unwrap_or(300) as usize,
            allow: v["allow"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect(),
        }
    }
    /// Why this message goes, if it does. `again` says how often the same person just wrote the same thing.
    pub fn why(&self, text: &str, rank: u64, again: impl FnOnce(&str) -> usize) -> Option<String> {
        if rank >= self.free {
            return None;
        }
        if let Some(h) = self.links.then(|| link(text, &self.allow)).flatten() {
            return Some(format!("link to {h}"));
        }
        if self.caps {
            let (all, up) = (text.bytes().filter(u8::is_ascii_alphabetic).count(), text.bytes().filter(u8::is_ascii_uppercase).count());
            if all >= 12 && up * 10 >= all * 7 {
                return Some("all caps".into());
            }
        }
        if self.long && text.encode_utf16().count() > self.max {
            return Some(format!("over {} characters", self.max));
        }
        (self.repeat && again(&text.to_lowercase()) >= 2).then(|| "the same message again".into())
    }
}
/// "10 seconds", "1 minute".
pub fn time(secs: u64) -> String {
    match secs {
        0..60 => format!("{secs} seconds"),
        60 => "1 minute".into(),
        _ => format!("{} minutes", secs / 60),
    }
}

/// The first web address that isn't allowed.
fn link(text: &str, allow: &[String]) -> Option<String> {
    let dot = regex_lite::Regex::new(r" *[(\[] *dot *[)\]] *").unwrap();
    let t = dot.replace_all(&text.to_lowercase(), ".").into_owned();
    let of = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-';
    let b = t.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if !of(b[i]) {
            i += 1;
            continue;
        }
        let from = i;
        while i < b.len() && of(b[i]) {
            i += 1;
        }
        let (path, far) = (b.get(i) == Some(&b'/'), b[..from].ends_with(b"://"));
        let h = t[from..i].trim_matches(['.', '-']);
        let p: Vec<&str> = h.split('.').collect();
        let end = p[p.len() - 1];
        if p.len() < 2 || p.iter().any(|x| x.is_empty()) || end.len() < 2 || !end.bytes().all(|c| c.is_ascii_lowercase()) {
            continue;
        }
        if !(far || path || p[0] == "www" || TLDS.split(' ').any(|x| x == end)) || allow.iter().any(|d| h == d || h.strip_suffix(d.as_str()).is_some_and(|r| r.ends_with('.'))) {
            continue;
        }
        return Some(h.into());
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_links_and_leaves_talk_alone() {
        let ok = ["clips.twitch.tv".to_string(), "youtube.com".into()];
        for (t, h) in [("look https://evil.example/x", "evil.example"), ("free at SKINZ.gg!", "skinz.gg"), ("bit.ly/abc", "bit.ly"), ("www.thing.zz", "www.thing.zz"), ("go to skinz (dot) com now", "skinz.com"), ("youtu.be/abc", "youtu.be"), ("notyoutube.com", "notyoutube.com"), ("https://clips.twitch.tv.evil.ru", "clips.twitch.tv.evil.ru"), ("ok youtube.com and bad.net", "bad.net")] {
            assert_eq!(link(t, &ok).as_deref(), Some(h), "{t}");
        }
        for t in ["gg wp...nice", "1.5 kd lol", "https://clips.twitch.tv/Abc", "m.youtube.com/watch", "it's 3.30 pm.", "cs2.exe crashed", "ok.so what", "a.b", "..", "v1.2.3/4", "", "ünï.çom"] {
            assert_eq!(link(t, &ok), None, "{t}");
        }
    }
    #[test]
    fn each_filter_and_who_it_skips() {
        let g = Guard { caps: true, long: true, repeat: true, free: 2, max: 20, ..Default::default() };
        let none = |_: &str| 0;
        assert_eq!(g.why("WHAT WAS THAT SHOT", 0, none).as_deref(), Some("all caps"));
        assert_eq!(g.why("WHAT WAS THAT SHOT", 2, none), None);
        assert_eq!(g.why("GG WP LOL", 0, none), None); // short shouts are fine
        assert_eq!(g.why(&"a".repeat(21), 1, none).as_deref(), Some("over 20 characters"));
        assert_eq!(g.why("Hi", 0, |t| if t == "hi" { 2 } else { 0 }).as_deref(), Some("the same message again"));
        assert_eq!(g.why("https://evil.example", 0, |_| 1), None); // links are off
        assert_eq!((time(10), time(60), time(600)), ("10 seconds".into(), "1 minute".into(), "10 minutes".into()));
    }
}
