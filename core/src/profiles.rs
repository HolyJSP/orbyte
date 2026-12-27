//! Profiles: each has its own sign-ins, stream keys, scenes and settings, such as one for a
//! person and one for the tournament they run. The first one is "main" and can't be deleted.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub color: String,
    /// Ask before going live, to catch the wrong account.
    #[serde(default)]
    pub ask: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Profiles {
    pub active: String,
    pub list: Vec<Profile>,
    /// Hotkeys that switch profile work in all of them, so they're kept here.
    pub keys: BTreeMap<String, String>,
    /// Ids are never used again, so an old key can't turn up in a new profile.
    next: u32,
}
impl Default for Profiles {
    fn default() -> Self {
        Profiles { active: "main".into(), list: vec![], keys: BTreeMap::new(), next: 1 }.ready()
    }
}

pub fn good_id(id: &str) -> bool {
    id == "main" || id.strip_prefix('p').is_some_and(|n| !n.is_empty() && n.len() < 8 && n.bytes().all(|b| b.is_ascii_digit()))
}
fn color(c: &str) -> String {
    if c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit()) { c.into() } else { "#2f7bff".into() }
}
fn name(n: &str) -> String {
    let n: String = n.trim().chars().filter(|c| !c.is_control()).take(24).collect();
    if n.is_empty() { "Profile".into() } else { n }
}

impl Profiles {
    /// Repairs what was loaded.
    pub fn ready(mut self) -> Self {
        let mut seen = std::collections::HashSet::new();
        self.list.retain(|p| good_id(&p.id) && seen.insert(p.id.clone()));
        if !self.has("main") {
            self.list.insert(0, Profile { id: "main".into(), name: "Personal".into(), color: "#2f7bff".into(), ask: false });
        }
        let top = self.list.iter().filter_map(|p| p.id[1..].parse::<u32>().ok()).max().unwrap_or(0);
        self.next = self.next.max(top + 1);
        if !self.has(&self.active) {
            self.active = "main".into();
        }
        self
    }
    pub fn has(&self, id: &str) -> bool {
        self.list.iter().any(|p| p.id == id)
    }
    pub fn now(&self) -> &Profile {
        self.list.iter().find(|p| p.id == self.active).unwrap_or(&self.list[0])
    }
    pub fn add(&mut self, n: &str, c: &str) -> Result<String, String> {
        if self.list.len() >= 20 {
            return Err("20 profiles is the most".into());
        }
        let id = format!("p{}", self.next);
        self.next += 1;
        self.list.push(Profile { id: id.clone(), name: name(n), color: color(c), ask: false });
        Ok(id)
    }
    pub fn change(&mut self, v: &Value) {
        if let Some(p) = self.list.iter_mut().find(|p| v["id"] == p.id.as_str()) {
            if let Some(n) = v["name"].as_str() {
                p.name = name(n);
            }
            if let Some(c) = v["color"].as_str() {
                p.color = color(c);
            }
            if let Some(a) = v["ask"].as_bool() {
                p.ask = a;
            }
        }
    }
    pub fn remove(&mut self, id: &str) -> Result<(), String> {
        if id == "main" {
            return Err("The first profile can't be deleted. You can rename it.".into());
        }
        if id == self.active {
            return Err("Switch to another profile first".into());
        }
        self.list.retain(|p| p.id != id);
        self.keys.remove(&format!("profile:{id}"));
        Ok(())
    }
}

/// Scenes and settings to start a new profile from, without anything tied to the old accounts.
pub fn copy(saved: &Value, logins: &[&str]) -> Value {
    let mut v = saved.clone();
    let Some(s) = v["S"].as_object_mut() else { return v };
    s.insert("dest".into(), json!({}));
    s.insert("acts".into(), json!([]));
    s.insert("sayTo".into(), json!([]));
    s.insert("title".into(), json!(""));
    s.insert("sent".into(), Value::Null);
    if let Some(x) = s.get_mut("xset").filter(|x| x.is_object()) {
        (x["on"], x["at"]) = (json!(false), json!(0));
    }
    if let Some(d) = s.get_mut("dset").filter(|d| d.is_object()) {
        (d["on"], d["at"], d["ping"], d["role"]) = (json!(false), json!(0), json!(""), json!(""));
    }
    if let Some(v) = s.get_mut("vcam").filter(|x| x.is_object()) {
        v["on"] = json!(false);
    }
    // Docks such as the old account's own chat page
    if let Some(d) = s.get_mut("webdocks").and_then(|d| d.as_array_mut()) {
        d.retain(|d| {
            let u = d["src"].as_str().unwrap_or("").to_lowercase();
            d["kind"] != "url" || !u.split(['/', '?', '&', '=']).any(|w| logins.iter().any(|l| !l.is_empty() && w == l.to_lowercase()))
        });
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keeps_profiles_apart() {
        let mut p = Profiles::default();
        assert_eq!((p.now().id.as_str(), p.list.len()), ("main", 1));
        let a = p.add("  Night Cup\n", "#e8a531").unwrap();
        assert_eq!((a.as_str(), p.list[1].name.as_str()), ("p1", "Night Cup"));
        p.keys.insert("profile:p1".into(), "F9".into());
        p.active = a.clone();
        assert!(p.remove("p1").is_err() && p.remove("main").is_err());
        p.active = "main".into();
        p.remove("p1").unwrap();
        assert!(p.keys.is_empty());
        assert_eq!(p.add("", "red").unwrap(), "p2"); // not p1 again
        assert_eq!((p.list[1].name.as_str(), p.list[1].color.as_str()), ("Profile", "#2f7bff"));
        p.change(&json!({ "id": "p2", "name": "Org", "ask": true }));
        assert!(p.list[1].ask && p.list[1].name == "Org");
        let back: Profiles = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(back.ready(), p);
    }
    #[test]
    fn repairs_a_damaged_list() {
        let p: Profiles = serde_json::from_value(json!({ "active": "p9", "list": [{ "id": "../x", "name": "a", "color": "" }, { "id": "p4", "name": "b", "color": "#fff" }, { "id": "p4", "name": "c", "color": "" }] })).unwrap();
        let mut p = p.ready();
        assert_eq!(p.list.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), ["main", "p4"]);
        assert_eq!((p.active.as_str(), p.list.len()), ("main", 2));
        assert_eq!(p.add("n", "").unwrap(), "p5");
        for bad in ["", "p", "p1/..", "P1", "main2", "p123456789"] {
            assert!(!good_id(bad), "{bad}");
        }
    }
    #[test]
    fn a_copy_leaves_the_account_behind() {
        let c = copy(&json!({ "docks": 1, "S": { "scenes": [1], "dest": { "twitch": true }, "title": "x", "acts": [1], "xset": { "on": true, "at": 5, "text": "t" }, "dset": { "on": true, "at": 5, "text": "d", "ping": "role", "role": "42" }, "webdocks": [
            { "kind": "url", "src": "https://www.twitch.tv/popout/JSP/chat" }, { "kind": "url", "src": "https://jspfans.com/" }, { "kind": "html", "src": "jsp" }] } }), &["jsp", ""]);
        let s = &c["S"];
        assert_eq!((&s["dest"], &s["title"], &s["scenes"], &c["docks"]), (&json!({}), &json!(""), &json!([1]), &json!(1)));
        assert_eq!((&s["xset"]["on"], &s["xset"]["text"], s["webdocks"].as_array().unwrap().len()), (&json!(false), &json!("t"), 2));
        assert_eq!(s["dset"], json!({ "on": false, "at": 0, "text": "d", "ping": "", "role": "" }));
    }
}
