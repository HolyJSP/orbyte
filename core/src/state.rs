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
    /// How hard the graphics card works on each frame: light, balanced or best.
    pub effort: String,
    /// Preview frames a second while another app is in front.
    #[serde(default = "thirty")]
    pub pfps: u32,
    /// Stop drawing the interface and preview while a game covers them.
    #[serde(default = "yes")]
    pub eco: bool,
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

impl State {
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
}
