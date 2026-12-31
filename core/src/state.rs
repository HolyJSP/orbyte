//! What the interface sends down: scenes, sound and output settings. Unknown fields are ignored
//! and missing ones get defaults, so an older settings file always loads.
use crate::look::{Look, Mask, Shape};
use serde::{Deserialize, Deserializer};
use std::collections::HashMap;

/// The interface stores on/off as either true/false or 1/0.
fn flag<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    Ok(match serde_json::Value::deserialize(d)? {
        serde_json::Value::Bool(b) => b,
        serde_json::Value::Number(n) => n.as_f64() != Some(0.0),
        _ => false,
    })
}

fn yes() -> bool {
    true
}
fn two() -> u32 {
    2
}
fn thirty() -> u32 {
    30
}

#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct State {
    pub scene: String,
    pub scenes: Vec<Scene>,
    pub ch: Vec<Channel>,
    pub out: Outputs,
    pub enc: String,
    /// H.264, HEVC or AV1. Sites that only take H.264 get that.
    pub codec: String,
    /// Studio mode: the scene being got ready, drawn beside the one viewers see.
    pub studio: Studio,
    /// Record each sound on a track of its own, as well as the mix.
    pub split: bool,
    /// The virtual camera: off when empty, or "l" or "v" for which picture it shows.
    pub vcam: Vcam,
    /// cut, fade, slide, black, wipe or sting
    pub trans: String,
    #[serde(rename = "transMs")]
    pub trans_ms: f64,
    pub sting: Sting,
    pub auto: f64,
    pub style: String,
    /// Lower the bitrate by itself when the upload can't keep up.
    #[serde(default = "yes")]
    pub adapt: bool,
    /// Keep the last minute ready for clips even when not live or recording.
    pub keep: bool,
    pub clip: Clip,
    pub plug: Plugins,
    /// Seconds between keyframes.
    #[serde(default = "two")]
    pub kf: u32,
    /// B-frames: sharper motion at the same bitrate.
    pub bframes: bool,
    /// Speak to NVIDIA's and AMD's encoders directly, for a better picture. Off goes through Windows.
    #[serde(default = "yes")]
    pub direct: bool,
    /// How hard the graphics card works on each frame: light, balanced or best.
    pub effort: String,
    /// Preview frames a second while another app is in front.
    #[serde(default = "thirty")]
    pub pfps: u32,
    /// How the sound meters look and move.
    pub vu: Vu,
    /// Stop drawing the interface and preview while a game covers them.
    #[serde(default = "yes")]
    pub eco: bool,
    /// Games come first: slow the preview down when the graphics card is full.
    #[serde(default = "yes")]
    pub first: bool,
    /// Safe drawing: whole windows and copied pictures, for graphics drivers that get the quick way wrong.
    #[serde(rename = "plainDraw")]
    pub plain: bool,
}
#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Vcam {
    pub on: bool,
    pub pic: String,
    pub big: bool,
}
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Clip {
    pub secs: f64,
    pub replay: f64,
}
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(default)]
pub struct Plugins {
    pub delay: bool,
}
impl Default for Plugins {
    fn default() -> Self {
        Plugins { delay: true }
    }
}
/// The stinger's timing; its pictures are loaded separately.
#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Sting {
    /// How far through (percent) the new scene takes over, hidden by the animation.
    pub cut: f64,
}
#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Scene {
    pub id: String,
    pub src: Vec<Source>,
}
#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Source {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    /// Position in percent of the picture: x, y, width, height.
    pub l: [f32; 4],
    pub v: [f32; 4],
    pub on: bool,
    /// Monitor, window or camera id.
    pub target: String,
    /// Scene shown by a nested scene.
    #[serde(rename = "ref")]
    pub scene: String,
    pub hue: String,
    /// Web pages, alerts, chat and Lottie: the page address, its size, and extra settings.
    pub url: String,
    pub w: u32,
    pub h: u32,
    pub css: String,
    pub opt: serde_json::Value,
    pub look: Look,
}
#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Channel {
    pub id: String,
    pub name: String,
    /// "in:<device id>", "out:<device id>" or "app:<exe name>".
    pub target: String,
    pub v: f32,
    pub mute: bool,
    /// Not used by the scene that's on now, so it fades out.
    pub away: bool,
    #[serde(deserialize_with = "flag")]
    pub mic: bool,
    pub r: Routes,
    pub fx: Vec<Effect>,
}
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Routes {
    #[serde(deserialize_with = "flag")]
    pub live: bool,
    #[serde(deserialize_with = "flag", default = "yes")]
    pub vod: bool,
    #[serde(deserialize_with = "flag")]
    pub rec: bool,
}
#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Effect {
    pub k: String,
    pub on: bool,
    pub v: Vec<f32>,
}
#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Outputs {
    pub l: Output,
    pub v: Output,
}
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Output {
    pub on: bool,
    pub res: String,
    pub fps: String,
    pub rate: f32,
}
impl Default for Output {
    fn default() -> Self {
        Output { on: false, res: "1920 × 1080".into(), fps: "60".into(), rate: 6.0 }
    }
}
impl Output {
    pub fn size(&self) -> (u32, u32) {
        let mut n = self.res.split('×').filter_map(|p| p.trim().parse::<u32>().ok());
        match (n.next(), n.next()) {
            (Some(w), Some(h)) if (160..=7680).contains(&w) && (160..=7680).contains(&h) => (w & !1, h & !1),
            _ => (1920, 1080),
        }
    }
    pub fn fps(&self) -> u32 {
        self.fps.parse().unwrap_or(60).clamp(1, 240)
    }
    pub fn kbps(&self) -> u32 {
        (self.rate.clamp(0.5, 60.0) * 1000.0) as u32
    }
}

fn size(n: u32, usual: u32) -> u32 {
    if n == 0 { usual } else { n.clamp(50, 3840) }
}

/// One rectangle to draw, back to front.
#[derive(Clone, Debug, PartialEq)]
pub struct Quad {
    pub source: String,
    pub kind: String,
    pub target: String,
    pub hue: String,
    /// 0..1 of the output picture: x, y, w, h.
    pub rect: [f32; 4],
    /// Visible area, for sources inside a nested scene.
    pub clip: [f32; 4],
    pub look: Look,
    /// The shape of the nested scene this is in, if it has one.
    pub mask: Option<Mask>,
}

/// A page the browser engine has to keep open for a scene.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub id: String,
    /// browser, alert, chat or lottie
    pub kind: String,
    pub url: String,
    pub w: u32,
    pub h: u32,
    pub css: String,
    pub opt: serde_json::Value,
}
impl Page {
    /// Can it stop completely while it's out of every scene? Alerts are heard in any scene, so those stay awake,
    /// and so do Orbyte's own pages, which hardly do anything until a message comes.
    pub fn may_sleep(&self) -> bool {
        const ALERTS: [&str; 12] = ["streamelements.com", "streamlabs.com", "ko-fi.com", "soundalerts.com", "tangia.co", "streamerbot", "tikfinity", "blerp.com", "throne.com", "fourthwall.com", "pally.gg", "alert"];
        match (self.kind.as_str(), self.opt["sleep"].as_str().unwrap_or("auto")) {
            ("lottie", _) | ("browser", "on") => true,
            ("browser", "auto") => {
                let u = self.url.to_lowercase();
                !ALERTS.iter().any(|a| u.contains(a)) && !self.opt["file"].as_str().unwrap_or("").to_lowercase().contains("alert")
            }
            _ => false,
        }
    }
}
#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Studio {
    pub on: bool,
    pub scene: String,
}

/// A video file in a scene.
#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Video {
    pub path: String,
    #[serde(rename = "loop")]
    pub repeat: bool,
    pub sound: bool,
    /// When it's over: "hold" the last picture, "hide" it, or a scene to go to (the interface does that).
    pub end: String,
}

pub fn is_page(kind: &str) -> bool {
    matches!(kind, "browser" | "alert" | "chat" | "lottie" | "plugin")
}

/// Put what the interface sent into what's kept (`latest` and `air`), and read the result.
///
/// Usually only the settings that changed arrive (`part`), so moving a fader doesn't send every
/// scene. If the result makes no sense, everything stays as it was.
pub fn merge(latest: &mut serde_json::Value, air: &mut serde_json::Value, v: &serde_json::Value) -> Result<State, String> {
    let new = v["s"].as_object().ok_or("Nothing was sent")?;
    let whole = v["part"] != true;
    if !whole && !latest["S"].is_object() {
        return Err("Only a part was sent".into());
    }
    let old_air = v.get("air").map(|a| std::mem::replace(air, a.clone()));
    let old = if whole {
        Err(std::mem::replace(latest, serde_json::json!({ "S": new, "docks": v["docks"] })))
    } else {
        let docks = std::mem::replace(&mut latest["docks"], v["docks"].clone());
        let all = latest["S"].as_object_mut().unwrap();
        Ok((docks, new.iter().map(|(k, x)| (k.clone(), all.insert(k.clone(), x.clone()))).collect::<Vec<_>>()))
    };
    let read = || -> Result<State, serde_json::Error> {
        let mut s = State::deserialize(&latest["S"])?;
        // Studio mode: viewers see a frozen copy, listed first. What's saved stays clean.
        if air["scenes"].as_array().is_some_and(|a| !a.is_empty()) {
            let mut shown = Vec::<Scene>::deserialize(&air["scenes"])?;
            shown.append(&mut s.scenes);
            s.scenes = shown;
            s.studio = Studio { on: true, scene: std::mem::replace(&mut s.scene, air["scene"].as_str().unwrap_or("").into()) };
            if air["cut"] == true {
                s.trans = "cut".into();
            }
        }
        Ok(s)
    };
    read().map_err(|e| {
        match old {
            Err(all) => *latest = all,
            Ok((docks, keys)) => {
                latest["docks"] = docks;
                let all = latest["S"].as_object_mut().unwrap();
                for (k, x) in keys {
                    match x {
                        Some(x) => drop(all.insert(k, x)),
                        None => drop(all.remove(&k)),
                    }
                }
            }
        }
        if let Some(a) = old_air {
            *air = a;
        }
        e.to_string()
    })
}

/// What the scenes on screen need, worked out once and kept until something changes.
#[derive(Default)]
pub struct Plan {
    shows: Vec<String>,
    quads: Vec<[Vec<Quad>; 2]>,
    /// Monitors, windows and cameras to copy from.
    pub targets: Vec<String>,
    /// Sources that are web pages, in a steady order.
    pub pages: Vec<String>,
    pub videos: Vec<(String, Option<Video>)>,
}
impl Plan {
    pub fn new(st: &State, shows: &[&str]) -> Plan {
        let mut p = Plan { shows: shows.iter().map(|s| s.to_string()).collect(), ..Default::default() };
        p.quads = shows.iter().map(|s| [st.quads(s, false), st.quads(s, true)]).collect();
        let sorted = |pick: &dyn Fn(&Quad) -> Option<&String>| {
            let mut all: Vec<String> = p.quads.iter().flatten().flatten().filter_map(pick).cloned().collect();
            all.sort();
            all.dedup();
            all
        };
        let targets = sorted(&|q| (!q.target.is_empty()).then_some(&q.target));
        let pages = sorted(&|q| is_page(&q.kind).then_some(&q.source));
        let videos = sorted(&|q| (q.kind == "video").then_some(&q.source)).into_iter().map(|id| { let v = st.video(&id); (id, v) }).collect();
        (p.targets, p.pages, p.videos) = (targets, pages, videos);
        p
    }
    pub fn is_for(&self, shows: &[&str]) -> bool {
        self.shows.iter().map(|s| s.as_str()).eq(shows.iter().copied())
    }
    pub fn quads(&self, scene: &str, vertical: bool) -> &[Quad] {
        self.shows.iter().position(|s| s == scene).map_or(&[], |i| &self.quads[i][vertical as usize])
    }
}

impl State {
    /// Would both make the same picture? Then only sound changed, and nothing needs drawing again.
    /// Every setting is named, so a new one can't be forgotten here.
    pub fn same_but_sound(&self, o: &State) -> bool {
        let State { ch: _, scene, scenes, out, enc, codec, studio, split, vcam, trans, trans_ms, sting, auto, style, adapt, keep, clip, plug, kf, bframes, effort, pfps, vu: _, eco, first: _, plain, direct: _ } = self;
        *scene == o.scene && *scenes == o.scenes && *out == o.out && *enc == o.enc && *codec == o.codec && *studio == o.studio && *split == o.split && *vcam == o.vcam && *trans == o.trans && *trans_ms == o.trans_ms && *sting == o.sting
            && *auto == o.auto && *style == o.style && *adapt == o.adapt && *keep == o.keep && *clip == o.clip && *plug == o.plug && *kf == o.kf && *bframes == o.bframes && *effort == o.effort && *pfps == o.pfps && *eco == o.eco && *plain == o.plain
    }
    pub fn pages(&self) -> Vec<Page> {
        let all = self.scenes.iter().flat_map(|s| &s.src).filter(|s| is_page(&s.kind) && (s.kind != "browser" || !s.opt["file"].as_str().unwrap_or("").is_empty() || s.url.starts_with("https://") || s.url.starts_with("http://")));
        all.map(|s| Page { id: s.id.clone(), kind: s.kind.clone(), url: s.url.clone(), w: size(s.w, 800), h: size(s.h, 450), css: s.css.clone(), opt: s.opt.clone() }).filter({
            // In studio mode the scene on air is a copy, listed first, with the same sources.
            let mut seen = std::collections::HashSet::new();
            move |p: &Page| seen.insert(p.id.clone())
        }).collect()
    }
    pub fn video(&self, source: &str) -> Option<Video> {
        let s = self.scenes.iter().flat_map(|s| &s.src).find(|s| s.id == source)?;
        serde_json::from_value(s.opt.clone()).ok().filter(|v: &Video| !v.path.is_empty())
    }
    /// How much later a camera is shown, in milliseconds. One camera has one delay, wherever it's used.
    pub fn camera_delay(&self, target: &str) -> u64 {
        self.scenes.iter().flat_map(|s| &s.src).filter(|s| s.target == target).filter_map(|s| s.opt["delay"].as_f64()).fold(0.0, f64::max).clamp(0.0, 500.0) as u64
    }
    /// Captured games and screens that hide Steam's overlay, and what's shown meanwhile: "" for the game standing
    /// still, or a scene.
    pub fn veiled(&self) -> Vec<(String, String)> {
        let mut l: Vec<(String, String)> = vec![];
        for s in self.scenes.iter().flat_map(|s| &s.src).filter(|s| s.target.starts_with("win:") || s.target.starts_with("mon:")) {
            let to = match s.opt["steam"].as_str() {
                Some("freeze") => "",
                Some(k) => match k.strip_prefix("scene:") {
                    // A scene that's gone, or one with the game in it, is no place to hide.
                    Some(id) if self.scenes.iter().any(|c| c.id == id) => id,
                    Some(_) => "",
                    None => continue,
                },
                None => continue,
            };
            if !l.iter().any(|x| x.0 == s.target) {
                l.push((s.target.clone(), to.into()));
            }
        }
        l
    }
    /// Seconds of finished video to hold for clips and replays.
    pub fn hold(&self) -> u64 {
        let s = self.clip.secs.max(self.clip.replay);
        if s <= 0.0 { 30 } else { s.clamp(5.0, 60.0) as u64 }
    }
    /// Does any live sound stay out of the Twitch VOD?
    pub fn splits_vod(&self) -> bool {
        self.ch.iter().any(|c| c.r.live && !c.r.vod)
    }
    /// Flatten a scene, following nested scenes, into what gets drawn.
    pub fn quads(&self, scene: &str, vertical: bool) -> Vec<Quad> {
        let by: HashMap<&str, &Scene> = self.scenes.iter().map(|s| (s.id.as_str(), s)).collect();
        let mut out = Vec::new();
        #[allow(clippy::too_many_arguments)]
        fn walk(by: &HashMap<&str, &Scene>, id: &str, vert: bool, frame: [f32; 4], clip: [f32; 4], depth: u32, fade: f32, mask: Option<Mask>, out: &mut Vec<Quad>) {
            let Some(s) = by.get(id) else { return };
            for x in s.src.iter().filter(|x| x.on) {
                let p = if vert { x.v } else { x.l };
                let r = [frame[0] + p[0] / 100.0 * frame[2], frame[1] + p[1] / 100.0 * frame[3], p[2] / 100.0 * frame[2], p[3] / 100.0 * frame[3]];
                let (l, t) = (clip[0].max(r[0]), clip[1].max(r[1]));
                let c = [l, t, (clip[0] + clip[2]).min(r[0] + r[2]) - l, (clip[1] + clip[3]).min(r[1] + r[3]) - t];
                if c[2] <= 0.0 || c[3] <= 0.0 {
                    continue;
                }
                if x.kind == "scene" {
                    if depth < 4 {
                        let m = if x.look.shape == Shape::Rect { mask } else { Some(Mask { rect: r, shape: x.look.shape, r: x.look.r }) };
                        walk(by, &x.scene, false, r, c, depth + 1, fade * x.look.op / 100.0, m, out);
                        if x.look.bw > 0.0 || x.look.gs > 0.0 {
                            // Its border and glow, on top of what's inside.
                            let look = Look { op: x.look.op * fade, ..x.look.clone() };
                            out.push(Quad { source: x.id.clone(), kind: "frame".into(), target: String::new(), hue: String::new(), rect: r, clip, look, mask });
                        }
                    }
                } else {
                    let look = Look { op: x.look.op * fade, ..x.look.clone() };
                    out.push(Quad { source: x.id.clone(), kind: x.kind.clone(), target: x.target.clone(), hue: x.hue.clone(), rect: r, clip, look, mask });
                }
            }
        }
        walk(&by, scene, vertical, [0.0, 0.0, 1.0, 1.0], [0.0, 0.0, 1.0, 1.0], 0, 1.0, None, &mut out);
        out
    }
}

/// Sound meters: how fast they fall, and whether they stay smooth while another app is in front.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Vu {
    pub fall: String,
    pub smooth: bool,
}
impl Default for Vu {
    fn default() -> Vu {
        Vu { fall: "fast".into(), smooth: true }
    }
}
impl Vu {
    /// dB a second.
    pub fn fall(&self) -> f32 {
        match self.fall.as_str() { "slow" => 12.0, "medium" => 24.0, _ => 48.0 }
    }
    /// Microseconds between pictures of the meters. `page` means the page draws them, which costs more.
    pub fn every(&self, away: bool, busy: bool, page: bool) -> u64 {
        if busy || away && !self.smooth {
            95_000
        } else if away {
            30_000
        } else if page {
            28_000
        } else {
            18_000
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_interface_state_and_nests_scenes() {
        let s: State = serde_json::from_str(r##"{"scene":"a","enc":"gpu","extra":1,
          "scenes":[{"id":"a","src":[{"id":"1","type":"bg","l":[0,0,100,100],"v":[0,0,100,100],"on":true,"hue":"#112233"},
                                    {"id":"2","type":"scene","ref":"b","l":[50,50,50,50],"v":[0,0,100,50],"on":true},
                                    {"id":"x","type":"bg","l":[0,0,9,9],"v":[0,0,9,9],"on":false}]},
                    {"id":"b","src":[{"id":"3","type":"screen","l":[0,0,200,100],"v":[0,0,1,1],"on":true},{"id":"4","type":"scene","ref":"b","l":[0,0,50,50],"on":true}]}],
          "ch":[{"id":"m","v":82,"mic":1,"r":{"live":1,"rec":0},"fx":[{"k":"gate","on":true,"v":[-38,-44]}]}],
          "out":{"l":{"on":true,"res":"1280 × 720","fps":"30","rate":4.5}}}"##).unwrap();
        assert_eq!(s.out.l.size(), (1280, 720));
        assert_eq!((s.out.l.fps(), s.out.l.kbps(), s.out.v.on), (30, 4500, false));
        assert!(s.ch[0].mic && s.ch[0].r.live && !s.ch[0].r.rec);
        let q = s.quads("a", false);
        assert_eq!(q[0].source, "1");
        assert_eq!(q[1].source, "3");
        assert_eq!(q[1].rect, [0.5, 0.5, 1.0, 0.5]);
        assert_eq!(q[1].clip, [0.5, 0.5, 0.5, 0.5]); // clipped to the nested scene
        assert!(q.len() < 10); // a scene that contains itself stops
        assert!(s.quads("missing", false).is_empty());
    }
    #[test]
    fn small_changes_add_up() {
        use serde_json::{Value, json};
        let (mut all, mut air) = (Value::Null, Value::Null);
        assert!(merge(&mut all, &mut air, &json!({ "part": true, "s": { "ch": [] } })).is_err() && all.is_null()); // nothing to add to yet
        let a = merge(&mut all, &mut air, &json!({ "s": { "scene": "a", "scenes": [{ "id": "a" }, { "id": "b" }], "ch": [{ "id": "m", "v": 80 }], "acts": [1] }, "docks": 1, "air": null })).unwrap();
        let b = merge(&mut all, &mut air, &json!({ "part": true, "s": { "ch": [{ "id": "m", "v": 20 }] }, "docks": 2 })).unwrap();
        assert_eq!((b.ch[0].v, b.scenes.len(), &all["docks"], &all["S"]["acts"]), (20.0, 2, &json!(2), &json!([1])));
        assert!(a.same_but_sound(&b) && a != b);
        let c = merge(&mut all, &mut air, &json!({ "part": true, "s": { "acts": [1, 2] }, "docks": 2 })).unwrap();
        assert_eq!(b, c); // activity is saved, but nothing about the stream changed
        let was = (all.clone(), air.clone());
        assert!(merge(&mut all, &mut air, &json!({ "part": true, "s": { "new": 1, "scenes": 7 }, "docks": 3, "air": 4 })).is_err());
        assert_eq!((&all, &air), (&was.0, &was.1)); // refused as a whole
        let d = merge(&mut all, &mut air, &json!({ "part": true, "s": {}, "docks": 2, "air": { "scene": "a~1", "cut": true, "scenes": [{ "id": "a~1" }] } })).unwrap();
        assert_eq!((d.scene.as_str(), d.studio.scene.as_str(), d.studio.on, d.scenes.len(), d.trans.as_str()), ("a~1", "a", true, 3, "cut"));
        assert_eq!(all["S"]["scenes"].as_array().unwrap().len(), 2); // the copy isn't saved
        let e = merge(&mut all, &mut air, &json!({ "part": true, "s": { "scene": "b" }, "docks": 2 })).unwrap();
        assert_eq!((e.scene.as_str(), e.studio.scene.as_str()), ("a~1", "b")); // still in studio mode
        assert!(!c.same_but_sound(&e));
        assert!(!merge(&mut all, &mut air, &json!({ "part": true, "s": {}, "docks": 2, "air": null })).unwrap().studio.on);
    }
    #[test]
    fn a_plan_matches_the_scenes() {
        let s: State = serde_json::from_str(r##"{"scene":"a","scenes":[{"id":"a","src":[{"id":"1","type":"screen","target":"mon:1","l":[0,0,100,100],"v":[0,0,100,100],"on":true},{"id":"2","type":"scene","ref":"b","l":[50,50,50,50],"v":[0,0,100,50],"on":true}]},
          {"id":"b","src":[{"id":"p","type":"browser","url":"https://a.example","l":[0,0,50,50],"v":[0,0,50,50],"on":true},{"id":"f","type":"video","opt":{"path":"x.mp4"},"l":[0,0,50,50],"v":[0,0,50,50],"on":true},{"id":"c","type":"cam","target":"cam:1","l":[0,0,50,50],"v":[0,0,0,0],"on":true}]}]}"##).unwrap();
        let p = Plan::new(&s, &["a", "b"]);
        for (z, v) in [("a", false), ("a", true), ("b", false), ("b", true)] {
            assert_eq!(p.quads(z, v), s.quads(z, v));
        }
        assert_eq!((p.targets.join(","), p.pages.join(","), p.videos.len(), p.videos[0].1.as_ref().unwrap().path.as_str()), ("cam:1,mon:1".into(), "p".into(), 1, "x.mp4"));
        assert!(p.is_for(&["a", "b"]) && !p.is_for(&["a"]) && p.quads("gone", false).is_empty());
    }
    #[test]
    fn studio_mode_keeps_what_viewers_see() {
        // The frozen copy comes first; the scene being edited has the same page, already changed.
        let s: State = serde_json::from_str(r##"{"scene":"a~1","studio":{"on":true,"scene":"a"},"scenes":[
          {"id":"a~1","src":[{"id":"w","type":"browser","url":"https://old.example","l":[0,0,50,50],"on":true}]},
          {"id":"a","src":[{"id":"w","type":"browser","url":"https://new.example","l":[50,50,50,50],"on":true}]}]}"##).unwrap();
        let p = s.pages();
        assert_eq!((p.len(), p[0].url.as_str()), (1, "https://old.example"));
        assert_eq!(s.quads(&s.scene, false)[0].rect[0], 0.0);
        assert_eq!(s.quads(&s.studio.scene, false)[0].rect[0], 0.5);
    }

    #[test]
    fn which_games_hide_the_steam_overlay() {
        let st = |a: &str| -> State { serde_json::from_str(&format!(r##"{{"scene":"a","scenes":[{{"id":"a","name":"A","src":[{{"id":"g","type":"window","name":"G","target":"win:cs2.exe|SDL_app|CS2","l":[0,0,9,9],"v":[0,0,9,9],"on":true,"opt":{a}}}]}},{{"id":"b","name":"B","src":[]}}]}}"##)).unwrap() };
        let one = |to: &str| vec![("win:cs2.exe|SDL_app|CS2".to_string(), to.to_string())];
        assert_eq!(st(r#"{"steam":"freeze"}"#).veiled(), one(""));
        assert_eq!(st(r#"{"steam":"scene:b"}"#).veiled(), one("b"));
        assert_eq!(st(r#"{"steam":"scene:gone"}"#).veiled(), one(""));
        assert!(st(r#"{"steam":""}"#).veiled().is_empty() && st("{}").veiled().is_empty());
    }
    #[test]
    fn only_quiet_pages_sleep() {
        let page = |kind: &str, url: &str, opt| super::Page { id: "a".into(), kind: kind.into(), url: url.into(), w: 1, h: 1, css: String::new(), opt };
        let none = serde_json::json!({});
        assert!(page("browser", "https://example.com/scores", none.clone()).may_sleep());
        assert!(page("lottie", "", none.clone()).may_sleep());
        assert!(!page("browser", "https://StreamElements.com/overlay/1", none.clone()).may_sleep());
        assert!(!page("alert", "", none.clone()).may_sleep() && !page("chat", "", none.clone()).may_sleep() && !page("plugin", "", none).may_sleep());
        // What you pick wins.
        assert!(page("browser", "https://streamelements.com/overlay/1", serde_json::json!({ "sleep": "on" })).may_sleep());
        assert!(!page("browser", "https://example.com/", serde_json::json!({ "sleep": "off" })).may_sleep());
        assert!(!page("browser", "", serde_json::json!({ "file": "C:\\x\\My Alerts.html" })).may_sleep());
    }
}
