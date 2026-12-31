//! Does the page's work while its browser is closed: chat commands, blocked words, timed messages, alerts, scene
//! rules, hotkeys, the delay timer and the numbers for the stream report.
//!
//! It hears the same messages the page would and answers with the same ones, so the rest of Orbyte can't tell the
//! difference. `tests/standin.py` plays one stream to both and compares them. What it can't do, like anything that
//! needs a window, it asks the page back for.
use crate::guard::Guard;
use serde_json::{Map, Value, json};
use std::collections::{BTreeSet, HashMap};

const MINUTE: u64 = 60_000;

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
/// A number the way JavaScript's `+x` reads it; anything else is 0.
fn n(v: &Value) -> f64 {
    v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())).unwrap_or(v.as_bool().unwrap_or(false) as u8 as f64)
}
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(_) => n(v) != 0.0,
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}
fn round(x: f64) -> i64 {
    (x + 0.5).floor() as i64
}
/// What JavaScript's `\s` matches.
fn space(c: char) -> bool {
    c.is_whitespace() && c != '\u{85}' || c == '\u{feff}'
}
fn words(t: &str) -> Vec<&str> {
    t.split(space).filter(|w| !w.is_empty()).collect()
}
/// The words and the gaps between them, in turns, starting and ending with a word (which may be empty).
fn pieces(t: &str) -> Vec<&str> {
    let (mut out, mut from, mut gap) = (vec![], 0, false);
    for (i, c) in t.char_indices() {
        if space(c) != gap {
            out.push(&t[from..i]);
            (from, gap) = (i, !gap);
        }
    }
    out.push(&t[from..]);
    if gap {
        out.push("");
    }
    out
}

// ── Commands: the same rules as in the page ──

#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    pub names: Vec<String>,
    /// 0 everyone, 1 subs, 2 VIPs, 3 mods.
    pub who: u64,
    pub wait: u64,
    pub reply: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Commands {
    pub list: Vec<Command>,
    /// Every so many minutes, this text.
    pub timers: Vec<(u64, String)>,
    pub block: Vec<String>,
}
impl Commands {
    pub fn read(text: &str) -> Commands {
        let re = |r: &str| regex_lite::Regex::new(r).unwrap();
        let (block, every, cmd, time) = (re(r"(?i)^block\s+(.+)$"), re(r"(?i)^every\s+(\d+)\s*(m|min|minutes|h|hours?)?\s*=\s*(.+)$"), re(r"^((?:!\S+?\s*,\s*)*!\S+?)\s*(?:\[([^\]]*)\])?\s*=\s*(.*)$"), re(r"^(\d+)\s*(s|m)?$"));
        let mut o = Commands::default();
        let mut seen: Vec<String> = vec![];
        'line: for raw in text.split('\n') {
            let l = raw.trim_matches(space);
            if l.is_empty() || l.starts_with('#') {
                continue;
            }
            if let Some(m) = block.captures(l) {
                o.block.push(m[1].into());
                continue;
            }
            if let Some(m) = every.captures(l) {
                let hours = m.get(2).is_some_and(|u| u.as_str().to_lowercase().starts_with('h'));
                o.timers.push((m[1].parse::<u64>().unwrap_or(1_000_000).saturating_mul(if hours { 60 } else { 1 }).max(1), m[3].into()));
                continue;
            }
            let Some(m) = cmd.captures(l) else { continue };
            if m[3].is_empty() {
                continue;
            }
            let names: Vec<String> = m[1].split(',').filter_map(|n| n.trim_matches(space).get(1..).map(|n| n.to_lowercase())).filter(|n| !n.is_empty()).collect();
            if names.iter().any(|n| seen.contains(n)) {
                continue;
            }
            let (mut who, mut wait) = (0, 5);
            for x in m.get(2).map_or("", |x| x.as_str()).split(',').map(|x| x.trim_matches(space).to_lowercase()).filter(|x| !x.is_empty()) {
                if let Some(w) = time.captures(&x) {
                    wait = w[1].parse::<u64>().unwrap_or(u64::MAX / 60_000).saturating_mul(if w.get(2).is_some_and(|u| u.as_str() == "m") { 60 } else { 1 });
                } else if let Some(i) = ["everyone", "subs", "vips", "mods"].iter().position(|w| *w == x) {
                    who = i as u64;
                } else {
                    continue 'line;
                }
            }
            seen.extend(names.iter().cloned());
            o.list.push(Command { names, who, wait, reply: m[3].into() });
        }
        o
    }
    /// The blocked word this contains, also when it's spelled with numbers, spaces or repeats.
    pub fn caught(&self, text: &str) -> Option<&str> {
        let t = squash(text);
        self.block.iter().find(|b| { let b = squash(b); !b.is_empty() && t.contains(&b) }).map(|b| b.as_str())
    }
}
fn squash(t: &str) -> String {
    let mut out = String::new();
    for c in t.to_lowercase().chars() {
        let c = match c { '0' => 'o', '1' => 'i', '3' => 'e', '4' => 'a', '5' => 's', '7' => 't', '@' => 'a', '$' => 's', c => c };
        if c.is_ascii_lowercase() && !out.ends_with(c) {
            out.push(c);
        }
    }
    out
}
/// The first `max` units, counted the way the page counts them.
fn cut(t: &str, max: usize) -> String {
    let mut used = 0;
    t.chars().take_while(|c| { used += c.len_utf16(); used <= max }).collect()
}

/// What to send on, and whether the page has to come back for the rest.
#[derive(Debug, Default, PartialEq)]
pub struct Did {
    pub out: Vec<Value>,
    pub wake: bool,
}

pub struct StandIn {
    /// Your settings, as last saved. Changes go out as a small `state` message.
    set: Map<String, Value>,
    changed: BTreeSet<&'static str>,
    /// Everything the page only had in memory, handed over and handed back.
    k: Value,
    cmds: Commands,
    emotes: HashMap<String, Value>,
    badges: Value,
    folks: Vec<(String, u64)>,
    folk: HashMap<String, usize>,
    /// The scene a program in front asks for, and when.
    rule: Option<(u64, String)>,
    glance: String,
    did: Did,
}

const BOTS: [&str; 8] = ["nightbot", "streamelements", "streamlabs", "moobot", "fossabot", "wizebot", "botrixoficial", "botrix"];

impl StandIn {
    /// `set` is the saved settings, `kept` what the page handed over, and `emotes` the last emote list, if there is one.
    pub fn new(set: &Value, kept: Value, emotes: &Value) -> StandIn {
        let set = set.as_object().cloned().unwrap_or_default();
        let folks: Vec<(String, u64)> = kept["folks"].as_array().into_iter().flatten().map(|f| (f[0].as_str().unwrap_or("").to_string(), n(&f[1]) as u64)).collect();
        let mut me = StandIn {
            cmds: Commands::read(set.get("cmdText").and_then(|t| t.as_str()).unwrap_or("")),
            folk: folks.iter().enumerate().map(|(i, f)| (f.0.clone(), i)).collect(),
            folks,
            set,
            k: kept,
            changed: Default::default(),
            emotes: Default::default(),
            badges: Value::Null,
            rule: None,
            glance: String::new(),
            did: Did::default(),
        };
        me.learn(emotes);
        me
    }
    fn learn(&mut self, m: &Value) {
        self.badges = m["b"].clone();
        self.emotes = m["l"].as_array().into_iter().flatten().map(|e| (s(e, "n").to_string(), e.clone())).collect();
    }
    fn get(&self, k: &str) -> &Value {
        self.set.get(k).unwrap_or(&Value::Null)
    }
    fn plug(&self, k: &str) -> bool {
        self.get("plug")[k] == true
    }
    fn live(&self) -> bool {
        self.k["live"] == true
    }
    fn send(&mut self, v: Value) {
        self.did.out.push(v);
    }
    fn wake(&mut self, m: &Value) {
        self.queue(m);
        self.did.wake = true;
    }
    /// For the page to deal with when it's back.
    fn queue(&mut self, m: &Value) {
        if !self.k["queue"].is_array() {
            self.k["queue"] = json!([]);
        }
        let q = self.k["queue"].as_array_mut().unwrap();
        // Only the newest of each kind of news, and a few messages.
        if m["t"] == "toast" {
            while q.iter().filter(|x| x["t"] == "toast").count() >= 3 {
                let i = q.iter().position(|x| x["t"] == "toast").unwrap();
                q.remove(i);
            }
        } else if !matches!(s(m, "t"), "hotkey" | "press") {
            q.retain(|x| x["t"] != m["t"]);
        }
        q.push(m.clone());
    }
    fn done(&mut self) -> Did {
        if !self.changed.is_empty() {
            let part: Map<String, Value> = std::mem::take(&mut self.changed).into_iter().map(|k| (k.to_string(), self.get(k).clone())).collect();
            self.did.out.push(json!({ "t": "state", "part": true, "s": part }));
        }
        std::mem::take(&mut self.did)
    }

    /// A message meant for the page.
    pub fn hear(&mut self, m: &Value, now: u64) -> Did {
        match s(m, "t") {
            "line" => self.line(m, now),
            "unline" => {
                if let Some(x) = self.chat().iter_mut().find(|x| truthy(&x["lid"]) && x["lid"] == m["id"]) {
                    x["gone"] = "Removed on Kick".into();
                    self.send(json!({ "t": "overlay", "m": { "t": "unline", "id": m["id"] } }));
                }
            }
            "clear" => {
                let hit = |x: &Value| x["gone"].is_null() && if m["id"].is_string() { x["tid"] == m["id"] } else { truthy(&x["uid"]) && x["uid"] == m["uid"] };
                let ids: Vec<Value> = self.chat().iter_mut().filter(|x| hit(x)).map(|x| { x["gone"] = "Removed on Twitch".into(); x["tid"].clone() }).collect();
                for id in ids {
                    self.send(json!({ "t": "overlay", "m": { "t": "unline", "id": id } }));
                }
            }
            "room" => {
                let t = &m["tags"];
                if truthy(&t["room-id"]) && t["room-id"] != self.k["room"] {
                    self.k["room"] = t["room-id"].clone();
                    self.send(json!({ "t": "emotes", "room": t["room-id"] }));
                }
                for k in ["slow", "subs-only", "emote-only", "followers-only"] {
                    if !t[k].is_null() {
                        self.k["modes"][k] = json!(n(&t[k]));
                    }
                }
            }
            "activity" => self.activity(m, now),
            "status" => {
                self.k["st0"] = m.clone();
                let lost = n(&m["dropped"]);
                let r = self.recap_on(|r| {
                    let first = r["base"].is_null();
                    if first {
                        r["base"] = json!(lost);
                    }
                    r["drop"] = json!(n(&r["drop"]).max(lost - n(&r["base"])));
                    first
                });
                if r == Some(true) {
                    self.changed.insert("recap");
                }
            }
            "info" => {
                for x in m["l"].as_array().into_iter().flatten() {
                    let mut x = x.clone();
                    x["got"] = json!(now);
                    let l = self.list("info");
                    match l.iter_mut().find(|y| y["site"] == x["site"]) {
                        Some(y) => *y = x,
                        None => l.push(x),
                    }
                }
                self.recap_see(now);
                let all: f64 = self.list("info").iter().filter(|x| truthy(&x["live"])).map(|x| n(&x["viewers"])).sum();
                let h = self.list("hist");
                h.push(json!(all));
                if h.len() > 120 {
                    h.remove(0);
                }
            }
            "front" => {
                let (exe, title) = (s(m, "exe").to_lowercase(), s(m, "title").to_lowercase());
                if exe == "orbyte.exe" {
                    return self.done();
                }
                let to = self.get("rules").as_array().into_iter().flatten().find(|r| {
                    let app = s(r, "app").to_lowercase();
                    if app.ends_with(".exe") { app == exe } else { title.contains(&app) }
                });
                // Only once you've stayed there for a second.
                self.rule = to.map(|r| (now + 1000, s(r, "to").to_string()));
            }
            "hotkey" | "press" => self.act(m, now),
            "clip" => {
                if m["play"] != true {
                    self.recap_add("clips", now);
                }
            }
            "marks" => {
                self.k["marks"] = m["l"].clone();
                if m["l"].as_array().into_iter().flatten().any(|x| x["id"] == m["new"] && truthy(&x["live"])) {
                    self.recap_add("marks", now);
                }
            }
            "video_end" => {
                let on = self.get("scene").clone();
                let to = self.get("scenes").as_array().into_iter().flatten().filter(|z| z["id"] == on).flat_map(|z| z["src"].as_array().into_iter().flatten()).find(|x| x["id"] == m["id"]);
                if let Some(id) = to.and_then(|x| x["opt"]["end"].as_str()).and_then(|e| e.strip_prefix("scene:")).map(String::from) {
                    self.scene(&id);
                }
            }
            "commands" => {
                if m["text"] != *self.get("cmdText") {
                    self.cmds = Commands::read(s(m, "text"));
                    self.put("cmdText", m["text"].clone());
                }
            }
            "emotes" => {
                self.learn(m);
                for x in self.chat() {
                    x.as_object_mut().map(|x| x.remove("parts"));
                }
            }
            "link" => self.k["links"][s(m, "src")] = json!({ "ok": m["ok"], "note": m["note"] }),
            "accounts" => {
                self.k["acc"] = m["a"].clone();
                self.queue(m);
            }
            "replaying" => self.k["replaying"] = m["on"].clone(),
            // Only worth something on screen, right now.
            "veil" | "peaks" | "hot" | "win" | "speed" | "ease" | "modes" | "person" | "lists" | "bench" => {}
            "live" | "rec" | "failed" | "confirm_close" | "redraw" | "profiles" | "camera" | "restored" | "resend" => self.wake(m),
            _ => self.queue(m),
        }
        self.done()
    }

    /// Once a second.
    pub fn tick(&mut self, now: u64) -> Did {
        if let Some((_, to)) = self.rule.take_if(|r| now >= r.0) {
            if self.plug("switcher") {
                self.scene(&to);
            }
        }
        if self.live() && self.plug("bot") {
            let t = n(&self.k["ticks"]) as u64 + 1;
            self.k["ticks"] = json!(t);
            for text in self.cmds.timers.iter().filter(|x| t % (x.0.saturating_mul(60)) == 0).map(|x| x.1.clone()).collect::<Vec<_>>() {
                for site in self.timed_to() {
                    self.send(json!({ "t": "chat", "op": "say", "a": text, "site": site }));
                }
            }
        } else {
            self.k["ticks"] = json!(0);
        }
        if self.live() && n(&self.k["delay"]) > 0.0 && truthy(&self.k["offAt"]) && now as f64 >= n(&self.k["offAt"]) {
            self.delay(0, now);
        }
        if self.live() && now as f64 - n(&self.k["infoAt"]) >= MINUTE as f64 {
            self.k["infoAt"] = json!(now);
            let a = &self.k["acc"];
            let mut w: Vec<&str> = vec![];
            if truthy(&a["signin"]) {
                w.push("twitch");
            }
            if truthy(&a["kickSign"]) {
                w.push("kick");
            }
            let yt = truthy(&a["ytSign"]) && now as f64 - n(&self.k["ytAt"]) > 55_000.0;
            if yt {
                w.push("youtube");
            }
            let ask = (!w.is_empty()).then(|| json!({ "t": "info", "sites": w }));
            if yt {
                self.k["ytAt"] = json!(now);
            }
            if let Some(a) = ask {
                self.send(a);
            }
        }
        if now as f64 - n(&self.k["touchAt"]) >= MINUTE as f64 {
            self.k["touchAt"] = json!(now);
            self.touch(now);
        }
        self.glance(now);
        self.done()
    }

    /// The page is back: what it needs to go on as if it had never been gone.
    pub fn finish(mut self) -> (Value, Did) {
        self.k["folks"] = self.folks.iter().map(|f| json!([f.0, f.1])).collect();
        if self.set.get("recap").is_some_and(|r| r.is_object()) {
            self.changed.insert("recap");
        }
        let d = self.done();
        (self.k, d)
    }

    fn list(&mut self, k: &str) -> &mut Vec<Value> {
        if !self.k[k].is_array() {
            self.k[k] = json!([]);
        }
        self.k[k].as_array_mut().unwrap()
    }
    fn chat(&mut self) -> &mut Vec<Value> {
        self.list("ch")
    }
    fn put(&mut self, k: &'static str, v: Value) {
        self.set.insert(k.into(), v);
        self.changed.insert(k);
    }

    // ── Chat ──

    fn line(&mut self, m: &Value, now: u64) {
        let p = match s(m, "site") { "twitch" => "T", "youtube" => "Y", "kick" => "K", _ => return };
        let safe = if p == "T" { truthy(&m["safe"]) } else { n(&m["rank"]) > 2.0 };
        if !self.plug("chat") && p != "T" {
            return;
        }
        let (who, text) = (s(m, "who").to_string(), s(m, "text").to_string());
        let mut x = self.entry(p, &who, &text, now);
        for k in ["rank", "uid", "em", "bd", "color", "first"] {
            if !m[k].is_null() {
                x[k] = m[k].clone();
            }
        }
        if truthy(&m["at"]) {
            x["at"] = m["at"].clone();
        }
        x[if p == "T" { "tid" } else { "lid" }] = m["id"].clone();
        let bad = (self.plug("bot") && !safe).then(|| self.cmds.caught(&text).map(String::from)).flatten();
        let guard = Guard::read(self.get("guard"));
        let caught = match &bad {
            Some(h) => Some((format!("“{h}”"), 0)),
            None if self.plug("bot") && !safe => {
                let rank = n(&m["rank"]) as u64;
                // The site's own time for the message, as the page does.
                let at = if truthy(&x["at"]) { n(&x["at"]) } else { now as f64 };
                let again = |t: &str| self.k["ch"].as_array().into_iter().flatten().filter(|c| c["p"] == p && c["who"] == who.as_str() && n(&c["at"]) > at - 30_020.0 && s(c, "text").to_lowercase() == t).count();
                guard.why(&text, rank, again).map(|w| (w, guard.act))
            }
            None => None,
        };
        let bad = caught.is_some();
        if let Some((why, out)) = caught {
            x["gone"] = format!("Chat Bot removed this{}: {why}", if out > 0 { format!(" and timed them out for {}", crate::guard::time(out)) } else { String::new() }).into();
            let mine = p == "T" || truthy(&self.k["acc"][if p == "Y" { "ytSign" } else { "kickSign" }]);
            let id = if truthy(&x["tid"]) { x["tid"].clone() } else { x["lid"].clone() };
            let mut act = |mut o: Value| {
                if p != "T" {
                    o["site"] = m["site"].clone();
                }
                self.send(o);
            };
            if mine && truthy(&id) {
                act(json!({ "t": "chat", "op": "delete", "a": id }));
            }
            if mine && out > 0 && truthy(&x["uid"]) {
                act(json!({ "t": "chat", "op": "timeout", "a": x["uid"].as_str().map_or_else(|| x["uid"].to_string(), String::from), "secs": out }));
            }
        } else {
            let (bd, parts) = (self.badges_of(p, &x), self.parts(p, &x, &text));
            self.send(json!({ "t": "overlay", "m": { "t": "line", "site": m["site"], "who": who, "text": text, "id": if truthy(&m["id"]) { m["id"].clone() } else { "".into() }, "bd": bd, "parts": parts } }));
            self.recap_chat(&who, now);
        }
        self.add(x);
        let mine = &self.k["acc"][match p { "T" => "login", "Y" => "ytSign", _ => "kickSign" }];
        if self.plug("bot") && !bad && truthy(mine) {
            if let Some(a) = self.reply(&text, &who, n(&m["rank"]) as u64, now) {
                self.send(json!({ "t": "chat", "op": "say", "a": a, "site": m["site"] }));
            }
        }
    }
    fn entry(&mut self, p: &str, who: &str, text: &str, now: u64) -> Value {
        let id = n(&self.k["cid"]) as u64 + 1;
        self.k["cid"] = json!(id);
        json!({ "id": id, "at": now, "p": p, "who": who, "text": text })
    }
    fn add(&mut self, x: Value) {
        let c = self.chat();
        c.push(x);
        if c.len() > 300 {
            c.remove(0);
        }
    }
    fn reply(&mut self, text: &str, user: &str, rank: u64, now: u64) -> Option<String> {
        if !text.starts_with('!') {
            return None;
        }
        let w = words(text);
        let name = w.first()?[1..].to_lowercase();
        let c = self.cmds.list.iter().find(|c| c.names.contains(&name)).filter(|c| rank >= c.who)?.clone();
        let k = c.names[0].as_str();
        if rank < 3 && now as f64 - n(&self.k["waits"][k]) < c.wait as f64 * 1000.0 {
            return None;
        }
        self.k["waits"][k] = json!(now);
        let uses = n(&self.k["uses"][k]) as u64 + 1;
        self.k["uses"][k] = json!(uses);
        let args = &w[1..];
        let target = args.first().copied().unwrap_or(user);
        let all: Vec<String> = self.cmds.list.iter().filter(|c| c.who == 0).map(|c| format!("!{}", c.names[0])).collect();
        // Filled in one pass, so a viewer can't smuggle in a {name} of their own.
        let (mut out, mut rest) = (String::new(), c.reply.as_str());
        while let Some(i) = rest.find('{') {
            out.push_str(&rest[..i]);
            rest = &rest[i..];
            let fill = [("{user}", user.to_string()), ("{target}", target.strip_prefix('@').unwrap_or(target).to_string()), ("{args}", args.join(" ")), ("{count}", uses.to_string()), ("{list}", all.join(", "))];
            match fill.iter().find(|f| rest.starts_with(f.0)) {
                Some(f) => {
                    out.push_str(&f.1);
                    rest = &rest[f.0.len()..];
                }
                None => {
                    out.push('{');
                    rest = &rest[1..];
                }
            }
        }
        out.push_str(rest);
        Some(cut(&out, 480)).filter(|a| !a.is_empty())
    }
    /// Timed messages go to every site you're live on and signed in to. "Another site" may be a relay that feeds
    /// Twitch, so it counts as Twitch.
    fn timed_to(&self) -> Vec<&'static str> {
        let a = &self.k["acc"];
        let on: Vec<&str> = a["sites"].as_array().into_iter().flatten().filter(|x| truthy(&x["has"]) && truthy(&self.get("dest")[s(x, "id")])).map(|x| s(x, "kind")).collect();
        [("login", "twitch"), ("ytSign", "youtube"), ("kickSign", "kick")].iter().filter(|(k, site)| truthy(&a[*k]) && (on.contains(site) || *site == "twitch" && on.contains(&"custom"))).map(|x| x.1).collect()
    }
    /// The message as words and pictures, for the chat box in your scene.
    fn parts(&self, p: &str, m: &Value, text: &str) -> Vec<Value> {
        let mut out: Vec<Value> = vec![];
        fn put(out: &mut Vec<Value>, x: Value) {
            match (out.last_mut(), &x) {
                (Some(Value::String(a)), Value::String(b)) => a.push_str(b),
                _ => out.push(x),
            }
        }
        let show = self.get("emotes") == &Value::Bool(true);
        let plain = |out: &mut Vec<Value>, t: &str| {
            for w in pieces(t) {
                match self.emotes.get(w).filter(|_| show) {
                    None => put(out, w.into()),
                    Some(e) => {
                        // Some emotes sit on top of the one before, so the gap between them goes.
                        let k = out.len();
                        if truthy(&e["z"]) && k > 1 && out[k - 1].as_str().is_some_and(|g| !g.is_empty() && g.chars().all(space)) && out[k - 2].is_object() {
                            out.pop();
                        }
                        put(out, e.clone());
                    }
                }
            }
        };
        if let (true, Some(em)) = (p == "T", m["em"].as_str().filter(|e| !e.is_empty())) {
            let c: Vec<char> = text.chars().collect();
            let mut r: Vec<(usize, usize, &str)> = vec![];
            for x in em.split('/') {
                let (id, at) = x.split_once(':').unwrap_or((x, ""));
                if id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {
                    continue;
                }
                r.extend(at.split(':').next().unwrap_or("").split(',').filter_map(|q| q.split_once('-')).filter_map(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?, id))).filter(|x: &(usize, usize, &str)| x.1 >= x.0));
            }
            r.sort_by_key(|x| x.0);
            let part = |a: usize, b: usize| c.get(a.min(c.len())..b.min(c.len())).unwrap_or_default().iter().collect::<String>();
            let mut i = 0;
            for (a, b, id) in r {
                if a < i {
                    continue;
                }
                plain(&mut out, &part(i, a));
                put(&mut out, json!({ "n": part(a, b + 1), "u": format!("https://static-cdn.jtvnw.net/emoticons/v2/{id}/default/dark/2.0"), "s": "Twitch" }));
                i = b + 1;
            }
            plain(&mut out, &part(i, c.len()));
        } else if let (true, Some(l)) = (p == "K", m["em"].as_array().filter(|e| !e.is_empty())) {
            for w in pieces(text) {
                match l.iter().rev().find(|e| e[0] == w) {
                    Some(e) => put(&mut out, json!({ "n": e[0], "u": e[1], "s": "Kick" })),
                    None => plain(&mut out, w),
                }
            }
        } else {
            plain(&mut out, text);
        }
        const FROM: [&str; 6] = ["https://cdn.7tv.app/", "https://cdn.betterttv.net/", "https://cdn.frankerfacez.com/", "https://static-cdn.jtvnw.net/", "https://files.kick.com/", "data:image/svg+xml,"];
        out.retain(|x| x != "");
        out.into_iter().map(|x| if x.is_object() && !FROM.iter().any(|f| s(&x, "u").starts_with(f)) { x["n"].clone() } else { x }).collect()
    }
    fn badges_of(&self, p: &str, m: &Value) -> Vec<Value> {
        let text = |v: &Value| v.as_str().map_or_else(|| if v.is_null() { String::new() } else { v.to_string() }, String::from);
        m["bd"].as_array().into_iter().flatten().filter_map(|b| {
            let (k, v) = (text(&b[0]), text(&b[1]));
            let pic = match p {
                "T" => self.badges[format!("{k}/{v}")][0].as_str().map(String::from),
                "K" if k == "subscriber" => {
                    let months = match n(&b[1]) as u64 { 0 => 1, m => m };
                    self.k["acc"]["kickBadges"].as_array().into_iter().flatten().filter(|x| n(&x[0]) as u64 <= months).last().and_then(|x| x[1].as_str()).map(String::from)
                }
                _ => None,
            };
            let icon = &self.k["badges"][&k];
            pic.map(|u| json!({ "u": u })).or_else(|| icon.is_array().then(|| json!({ "i": icon[0], "c": icon[1] })))
        }).take(4).collect()
    }

    // ── Activity ──

    fn plural(&self, v: &Value, w: &str) -> String {
        let x = n(v);
        let digits = (x.abs() as u64).to_string();
        let sep = self.k["sep"].as_str().unwrap_or(",");
        let mut t = String::new();
        for (i, c) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i) % 3 == 0 {
                t.push_str(sep);
            }
            t.push(c);
        }
        format!("{t} {w}{}", if x == 1.0 { "" } else { "s" })
    }
    fn act_line(&self, a: &Value) -> String {
        let raw = |v: &Value| v.as_str().map_or_else(|| v.to_string(), String::from);
        let tier = if truthy(&a["tier"]) { format!(" at tier {}", raw(&a["tier"])) } else { String::new() };
        let money = if truthy(&a["money"]) { raw(&a["money"]) } else { String::new() };
        match s(a, "kind") {
            "follow" => "followed".into(),
            "sub" => format!("subscribed{tier}"),
            "resub" => format!("subscribed for {}{tier}", self.plural(&a["n"], "month")),
            "member" => "became a member".into(),
            "gift" => format!("gifted {}{tier}", self.plural(&if truthy(&a["n"]) { a["n"].clone() } else { json!(1) }, "sub")),
            "cheer" => format!("cheered {}", self.plural(&a["n"], "bit")),
            "tip" => format!("tipped {money}"),
            "superchat" => format!("sent {money}"),
            "raid" => format!("raided with {}", self.plural(&a["n"], "viewer")),
            "redeem" => format!("used {}", if truthy(&a["what"]) { raw(&a["what"]) } else { "a reward".into() }),
            _ => String::new(),
        }
    }
    fn activity(&mut self, a: &Value, now: u64) {
        if !["follow", "sub", "resub", "member", "gift", "cheer", "tip", "superchat", "raid", "redeem"].contains(&s(a, "kind")) {
            return;
        }
        self.recap_act(a, now);
        let cid = n(&self.k["cid"]) as u64;
        let who = cut(if s(a, "who").is_empty() { "Someone" } else { s(a, "who") }, 60);
        let mut x = json!({ "id": format!("b{now:x}{cid:x}"), "at": now, "site": a["site"], "kind": a["kind"], "who": who });
        for k in ["n", "money", "tier", "what"] {
            if truthy(&a[k]) {
                x[k] = a[k].clone();
            }
        }
        if truthy(&a["text"]) {
            x["text"] = cut(s(a, "text"), 200).into();
        }
        let line = self.act_line(&x);
        let mut l = self.get("acts").as_array().cloned().unwrap_or_default();
        l.push(x.clone());
        if l.len() > 80 {
            l.remove(0);
        }
        self.put("acts", l.into());
        let said = if x["text"].is_string() { format!("{line}: {}", s(&x, "text")) } else { line.clone() };
        let mut m = self.entry("A", &who, &said, now);
        (m["act"], m["site"], m["aid"]) = (x["kind"].clone(), x["site"].clone(), x["id"].clone());
        self.add(m);
        if !truthy(self.get("alertsOff")) {
            self.send(json!({ "t": "overlay", "m": { "t": "alert", "kind": x["kind"], "who": who, "line": line, "text": s(&x, "text") } }));
        }
    }

    // ── Scenes, hotkeys and the delay ──

    fn scene(&mut self, id: &str) {
        if *self.get("scene") == id || !self.get("scenes").as_array().is_some_and(|l| l.iter().any(|z| z["id"] == id)) {
            return;
        }
        self.put("scene", id.into());
        // Sounds that only belong to some scenes.
        let mut ch = self.get("ch").clone();
        for c in ch.as_array_mut().into_iter().flatten() {
            c["away"] = json!(c["only"].as_array().is_some_and(|o| !o.iter().any(|x| x == id)));
        }
        self.put("ch", ch);
    }
    fn act(&mut self, m: &Value, now: u64) {
        let (a, rec, clip) = (s(m, "a"), self.k["rec"] == true, self.get("clip").clone());
        if let Some(id) = a.strip_prefix("scene:") {
            return self.scene(id);
        }
        match a {
            "mute" => {
                let mut ch = self.get("ch").clone();
                if let Some(c) = ch.as_array_mut().into_iter().flatten().find(|c| truthy(&c["mic"])) {
                    c["mute"] = json!(!truthy(&c["mute"]));
                    self.put("ch", ch);
                }
            }
            "record" => self.send(json!({ "t": "record", "on": !rec })),
            "clip" => self.send(json!({ "t": "clip", "secs": clip["secs"] })),
            "mark" => self.send(json!({ "t": "mark", "twitch": truthy(self.get("markTw")) })),
            "steam" => self.send(json!({ "t": "veil" })),
            "replay" if self.k["replaying"] == true => self.send(json!({ "t": "stop_replay" })),
            "replay" => self.send(json!({ "t": "clip", "secs": clip["replay"], "speed": clip["speed"], "play": true })),
            "delay" => self.delay(30, now),
            "live" => self.delay(0, now),
            "end" if self.live() => self.send(json!({ "t": "stream", "on": false })),
            "end" => {}
            // Press twice to end.
            "stream" if self.live() => {
                if (now as f64) - n(&self.k["endAsk"]) < 3000.0 {
                    self.k["endAsk"] = json!(0);
                    self.send(json!({ "t": "stream", "on": false }));
                } else {
                    self.k["endAsk"] = json!(now);
                }
            }
            "pause" if !rec => {}
            "start" if self.live() => {}
            // Going live, profiles, the preview, plugins and pausing need the page.
            _ => self.wake(m),
        }
    }
    fn delay(&mut self, secs: u64, now: u64) {
        if !self.plug("delay") || !self.live() {
            return;
        }
        let auto = n(self.get("auto"));
        let style = self.get("style").clone();
        self.send(json!({ "t": "delay", "s": secs, "style": style }));
        self.k["delay"] = json!(secs);
        self.k["offAt"] = json!(if secs > 0 && auto > 0.0 { now + (auto * MINUTE as f64) as u64 } else { 0 });
    }
    /// What the phone and Stream Deck remote show.
    fn glance(&mut self, now: u64) {
        if self.k["remote"] != true {
            return;
        }
        let scenes: Vec<Value> = self.get("scenes").as_array().into_iter().flatten().map(|z| json!({ "id": z["id"], "name": z["name"], "c": z["c"] })).collect();
        let muted = self.get("ch").as_array().into_iter().flatten().find(|c| truthy(&c["mic"])).is_some_and(|c| truthy(&c["mute"]));
        let mut g = json!({ "scenes": scenes, "scene": self.get("scene"), "live": self.live(), "busy": false, "rec": self.k["rec"] == true, "muted": muted, "delay": self.k["delay"] });
        let j = g.to_string();
        if j == self.glance && !self.live() {
            return;
        }
        self.glance = j;
        g["liveFor"] = json!(if self.live() { now.saturating_sub(n(&self.k["since"]) as u64) } else { 0 });
        self.send(json!({ "t": "glance", "s": g }));
    }

    // ── Numbers for the stream report ──

    /// Does something to the report being kept, if there is one.
    fn recap_on<T>(&mut self, f: impl FnOnce(&mut Value) -> T) -> Option<T> {
        if !self.live() {
            return None;
        }
        self.set.get_mut("recap").filter(|r| r.is_object() && !truthy(&r["end"])).map(f)
    }
    fn recap_chat(&mut self, who: &str, now: u64) {
        let on = self.recap_on(|r| {
            if r["c"].is_array() {
                let i = fit(r, now);
                let c = r["c"].as_array_mut().unwrap();
                if c.len() <= i {
                    c.resize(i + 1, Value::Null);
                }
                c[i] = json!(n(&c[i]) as u64 + 1);
                return true;
            }
            false
        });
        if on != Some(true) {
            return;
        }
        match self.folk.get(who) {
            Some(i) => self.folks[*i].1 += 1,
            None if self.folks.len() < 20_000 => {
                self.folk.insert(who.into(), self.folks.len());
                self.folks.push((who.into(), 1));
            }
            None => {}
        }
    }
    fn recap_time(&mut self, kind: &str, who: Option<&str>, now: u64) {
        if let Some(r) = self.set.get_mut("recap").filter(|r| r["times"].is_array()) {
            let at = (if truthy(&r["end"]) { n(&r["end"]).min(now as f64) } else { now as f64 } - n(&r["at"])) as i64;
            let t = r["times"].as_array_mut().unwrap();
            if t.len() < 200 {
                t.push(who.map_or_else(|| json!([at, kind]), |w| json!([at, kind, w])));
            }
        }
    }
    fn recap_add(&mut self, kind: &str, now: u64) {
        let live = self.live();
        let Some(r) = self.set.get_mut("recap").filter(|r| r.is_object()) else { return };
        let end = n(&r["end"]);
        if if end > 0.0 { now as f64 - end > 10_000.0 } else { !live } {
            return;
        }
        r[kind] = json!(n(&r[kind]) as u64 + 1);
        self.recap_time(kind, None, now);
        self.changed.insert("recap");
        if end > 0.0 {
            let r = self.get("recap").clone();
            self.send(json!({ "t": "report_add", "r": r }));
        }
    }
    fn recap_act(&mut self, a: &Value, now: u64) {
        if self.recap_on(|_| ()).is_none() {
            return;
        }
        let (k, via) = (s(a, "kind"), truthy(&a["via"]));
        if k == "raid" && !via {
            let who = cut(if s(a, "who").is_empty() { "someone" } else { s(a, "who") }, 40);
            self.recap_time(k, Some(&who), now);
        }
        // StreamElements repeats what Kick and YouTube already told us, apart from free channel subscribers.
        let free = k == "follow" || k == "sub" && a["site"] == "youtube";
        if via && !free && truthy(&self.k["links"][s(a, "site")]["ok"]) {
            return;
        }
        self.recap_on(|r| {
            let mut add = |key: &str, by: f64| r[key] = json!(n(&r[key]) + by);
            let many = match n(&a["n"]) { 0.0 => 1.0, x => x };
            match k {
                _ if free => add("follows", 1.0),
                "sub" | "member" => add("subs", 1.0),
                "gift" => {
                    add("subs", many);
                    add("gifts", many);
                }
                "resub" => add("resubs", 1.0),
                "cheer" => add("bits", n(&a["n"])),
                "tip" | "superchat" if n(&a["amount"]) > 0.0 => {
                    let c = if s(a, "cur").is_empty() { "USD" } else { s(a, "cur") };
                    r["tips"][c] = json!(n(&r["tips"][c]) + n(&a["amount"]));
                }
                _ => {}
            }
        });
        self.changed.insert("recap");
    }
    fn recap_see(&mut self, now: u64) {
        let info = self.list("info").clone();
        let more = self.recap_on(|r| {
            let l: Vec<&Value> = info.iter().filter(|x| truthy(&x["live"]) && !truthy(&x["error"]) && n(&x["got"]) >= n(&r["at"])).collect();
            let seen: Vec<f64> = l.iter().filter(|x| !x["viewers"].is_null()).map(|x| n(&x["viewers"])).collect();
            if seen.is_empty() {
                return false;
            }
            let v = seen.iter().sum::<f64>();
            if r["v"].is_array() {
                let i = fit(r, now);
                let l = r["v"].as_array_mut().unwrap();
                if l.len() <= i {
                    l.resize(i + 1, Value::Null);
                }
                l[i] = json!(if l[i].is_null() { v as i64 } else { round((n(&l[i]) + v) / 2.0) });
            }
            let mut save = false;
            let at = now as f64 - n(&r["at"]);
            let game = l.iter().map(|x| s(x, "category")).find(|c| !c.is_empty()).unwrap_or("");
            if let Some(g) = r["games"].as_array_mut().filter(|g| !game.is_empty() && g.len() <= 40 && g.last().is_none_or(|g| g["name"] != game)) {
                g.push(json!({ "name": cut(game, 80), "at": if g.is_empty() { 0 } else { at as i64 } }));
                save = true;
            }
            if r["peak"].is_null() || v > n(&r["peak"]) {
                (r["peak"], r["peakAt"]) = (json!(v), json!(at as i64));
                save = true;
            }
            save
        });
        if more == Some(true) {
            self.changed.insert("recap");
        }
    }
    fn touch(&mut self, now: u64) {
        let a = self.k["acc"].clone();
        let has = |k: &str| truthy(&a[k]);
        let (yt, se) = (has("ytSign") || has("youtube") && has("hasYoutube"), has("hasStreamelements"));
        let can = [("viewers", has("signin") || has("ytSign") || has("kickSign")), ("follows", has("signin") || se), ("subs", has("signin") || se || has("kick") || yt), ("tips", se || yt)];
        let many = self.folks.len();
        let mut top: Vec<&(String, u64)> = vec![];
        for f in self.folks.iter().filter(|f| !BOTS.contains(&f.0.to_lowercase().as_str())) {
            if top.len() < 5 || f.1 > top[4].1 {
                top.push(f);
                top.sort_by(|a, b| b.1.cmp(&a.1));
                top.truncate(5);
            }
        }
        let top: Value = top.iter().map(|f| json!([f.0, f.1])).collect();
        let kbps = n(&self.k["st0"]["kbps"]);
        let on = self.recap_on(|r| {
            r["seen"] = json!(now);
            for (k, v) in can {
                if v {
                    r["can"][k] = json!(1);
                }
            }
            if r["c"].is_array() && many > 0 {
                r["folks"] = json!(n(&r["folks"]).max(many as f64));
                r["top"] = top;
            }
            if r["kb"].is_array() && kbps > 0.0 {
                r["kb"][0] = json!(n(&r["kb"][0]) + round(kbps) as f64);
                r["kb"][1] = json!(n(&r["kb"][1]) + 1.0);
            }
        });
        if on.is_some() {
            self.changed.insert("recap");
        }
    }
}

/// Which minute this is. A very long stream halves its detail instead of growing.
fn fit(r: &mut Value, now: u64) -> usize {
    let at = |r: &Value| ((now as f64 - n(&r["at"])) / MINUTE as f64 / n(&r["step"]).max(1.0)).floor().max(0.0) as usize;
    while at(r) >= 360 {
        for (k, both) in [("v", false), ("c", true)] {
            let l: Vec<Value> = r[k].as_array().into_iter().flatten().as_slice_pairs().map(|(a, b)| match (both, a.is_null(), b.is_null()) {
                (true, ..) => json!((n(a) + n(b)) as i64),
                (_, true, _) => b.clone(),
                (_, _, true) => a.clone(),
                _ => json!(round((n(a) + n(b)) / 2.0)),
            }).collect();
            r[k] = l.into();
        }
        r["step"] = json!(n(&r["step"]) as u64 * 2);
    }
    at(r)
}
trait Pairs<'a> {
    fn as_slice_pairs(self) -> std::vec::IntoIter<(&'a Value, &'a Value)>;
}
impl<'a, I: Iterator<Item = &'a Value>> Pairs<'a> for I {
    fn as_slice_pairs(self) -> std::vec::IntoIter<(&'a Value, &'a Value)> {
        let l: Vec<&Value> = self.collect();
        l.chunks(2).map(|c| (c[0], c.get(1).copied().unwrap_or(&Value::Null))).collect::<Vec<_>>().into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn start(set: Value, kept: Value) -> StandIn {
        let mut s = json!({ "plug": { "chat": true, "bot": true, "delay": true, "switcher": true }, "scene": "a", "scenes": [{ "id": "a", "name": "A", "src": [] }, { "id": "b", "name": "B", "src": [] }], "ch": [{ "id": "m", "mic": true, "mute": false, "only": ["b"] }], "clip": { "secs": 45, "replay": 10, "speed": 1 }, "emotes": true, "acts": [], "rules": [{ "app": "cs2.exe", "to": "b" }] });
        s.as_object_mut().unwrap().extend(set.as_object().cloned().unwrap_or_default());
        StandIn::new(&s, kept, &Value::Null)
    }
    #[test]
    fn needs_the_page_only_when_it_has_to() {
        let mut m = start(json!({}), json!({ "live": true }));
        for a in ["clip", "mark", "mute", "replay", "record", "scene:b", "delay", "live", "stream", "pause"] {
            assert!(!m.hear(&json!({ "t": "hotkey", "a": a }), 10_000).wake, "{a}");
        }
        for a in ["studio", "take", "preview", "profile:x", "plug:x:y"] {
            assert!(m.hear(&json!({ "t": "hotkey", "a": a }), 10_000).wake, "{a}");
        }
        assert!(m.hear(&json!({ "t": "live", "on": false }), 10_000).wake);
        assert!(!m.hear(&json!({ "t": "peaks" }), 10_000).wake);
        let (k, _) = m.finish();
        assert_eq!(k["queue"].as_array().unwrap().len(), 6); // in order, for the page
        assert_eq!(k["queue"][5]["t"], "live");
    }
    #[test]
    fn scene_changes_carry_the_sounds_along() {
        let mut m = start(json!({}), json!({}));
        m.hear(&json!({ "t": "front", "exe": "cs2.exe", "title": "" }), 1000);
        assert_eq!(m.tick(1500).out.len(), 0);
        let d = m.tick(2100);
        assert_eq!((&d.out[0]["s"]["scene"], &d.out[0]["s"]["ch"][0]["away"]), (&json!("b"), &json!(false)));
        // Back in front of something else before the second is over: nothing happens.
        m.hear(&json!({ "t": "hotkey", "a": "scene:a" }), 3000);
        m.hear(&json!({ "t": "front", "exe": "cs2.exe", "title": "" }), 4000);
        m.hear(&json!({ "t": "front", "exe": "chrome.exe", "title": "x" }), 4200);
        assert!(m.tick(6000).out.is_empty());
    }
    #[test]
    fn replies_cant_be_tricked() {
        let mut m = start(json!({ "cmdText": "!hi = hello {target} from {user}, {count}" }), json!({ "acc": { "login": "me" } }));
        let d = m.hear(&json!({ "t": "line", "site": "twitch", "who": "{list}", "text": "!hi @{count}", "id": "1", "rank": 0 }), 100_000);
        assert_eq!(d.out[1]["a"], "hello {count} from {list}, 1");
        assert!(!d.out.iter().any(|x| x["op"] == "delete"));
    }
}
