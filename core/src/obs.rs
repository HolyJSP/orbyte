//! Reads an OBS setup and turns it into Orbyte's: scenes, looks, sounds, hotkeys, video settings,
//! transition, docks and the streaming site. What can't come over is listed with the reason.
use serde_json::{Map, Value, json};
use crate::find::Found;
use std::collections::{BTreeMap, HashMap, HashSet};

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
fn f(v: &Value, or: f64) -> f64 {
    v.as_f64().unwrap_or(or)
}
fn r1(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
/// OBS stores colors as ABGR.
fn hex(v: &Value) -> Option<String> {
    v.as_u64().map(|c| format!("#{:02x}{:02x}{:02x}", c & 255, c >> 8 & 255, c >> 16 & 255))
}
/// "Title:Class:program.exe", with ":" inside a part written as "#3A".
fn window(w: &str) -> Option<(String, String)> {
    let p: Vec<String> = w.split(':').map(|x| x.replace("#3A", ":").replace("#22", "#")).collect();
    let [title, class, exe] = &p[..] else { return None };
    (!exe.is_empty()).then(|| (format!("win:{exe}|{class}|{title}"), if title.is_empty() { exe.clone() } else { title.clone() }))
}

const FULL: [f64; 4] = [0.0, 0.0, 100.0, 100.0];
const COLORS: [&str; 6] = ["#E8B931", "#4FB6D8", "#D77BB4", "#9A86F2", "#E07A5F", "#9AA7F0"];

/// One OBS source as (our kind, extra fields, its own size in pixels if known).
type Got = (&'static str, Map<String, Value>, Option<(f64, f64)>);
/// Where a file is now and how big its picture is, or None if it's gone.
pub type Look<'a> = &'a dyn Fn(&str) -> Option<Found>;
fn kind_of(x: &Value) -> String {
    let id = s(x, "versioned_id").trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches("_v").to_string();
    if id.is_empty() { s(x, "id").to_string() } else { id }
}
/// The source, or why it can't come over. `note` says what happened to its file.
fn source(x: &Value, canvas: (f64, f64), find: Look, note: &mut Option<String>) -> Result<Got, &'static str> {
    let set = &x["settings"];
    let mut file = |p: &str| -> (String, Option<(f64, f64)>) {
        match find(p) {
            Some(f) => {
                if f.moved {
                    *note = Some(format!("Its file had moved. Using {}", f.path));
                }
                (f.path, f.size)
            }
            None => {
                *note = Some(format!("Its file is missing: {p}"));
                (p.to_string(), None)
            }
        }
    };
    let m = |v: Value| v.as_object().cloned().unwrap_or_default();
    // OBS leaves Steam's overlay out of a captured game unless it was told not to.
    let opt = if s(x, "id") == "game_capture" && set["capture_overlays"] != true { json!({ "steam": "freeze" }) } else { json!({}) };
    Ok(match kind_of(x).as_str() {
        // OBS and Windows name screens differently, so this points at the main one.
        "monitor_capture" => ("screen", m(json!({ "target": "mon:main" })), Some(canvas)),
        "window_capture" | "game_capture" => match window(s(set, "window")) {
            Some((t, _)) => ("window", m(json!({ "target": t, "opt": opt })), Some(canvas)),
            None if s(x, "id") == "game_capture" => ("screen", m(json!({ "target": "mon:main", "opt": opt })), Some(canvas)),
            None => return Err("No window was picked in OBS"),
        },
        "dshow_input" => {
            let d = s(set, "video_device_id");
            let link = d.split_once(':').map_or(d, |p| p.1).replace("#3A", ":").replace("#22", "#");
            ("cam", m(json!({ "target": format!("cam:{link}") })), Some((1920.0, 1080.0)))
        }
        "image_source" => {
            if s(set, "file").is_empty() {
                return Err("No picture was picked in OBS");
            }
            let (p, size) = file(s(set, "file"));
            ("image", m(json!({ "path": p })), size)
        }
        // Only the first picture: Orbyte has no slideshow.
        "slideshow" => match first(&set["files"]) {
            Some(p) => {
                let (p, size) = file(&p);
                ("image", m(json!({ "path": p })), size)
            }
            None => return Err("The slideshow has no pictures"),
        },
        "ffmpeg_source" | "vlc_source" => {
            let p = if kind_of(x) == "vlc_source" { first(&set["playlist"]) } else { Some(s(set, "local_file").to_string()).filter(|p| !p.is_empty() && set["is_local_file"] != false) };
            let Some(p) = p else { return Err("It plays from a web address or has no file") };
            let hold = set["clear_on_media_end"] == false;
            let (p, size) = file(&p);
            ("video", m(json!({ "opt": { "path": p, "loop": set["looping"].as_bool().or(set["loop"].as_bool()).unwrap_or(false), "sound": x["muted"] != true, "end": if hold { "hold" } else { "hide" } } })), size.or(Some(canvas)))
        }
        "text_gdiplus" | "text_ft2_source" => ("text", m(json!({ "text": s(set, "text"), "hue": hex(&set["color"]).or(hex(&set["color1"])).unwrap_or("#ffffff".into()) })), Some(words(set))),
        "color_source" => ("bg", m(json!({ "hue": hex(&set["color"]).unwrap_or("#000000".into()) })), Some((f(&set["width"], canvas.0), f(&set["height"], canvas.1)))),
        "browser_source" => {
            let (w, h) = (f(&set["width"], 800.0), f(&set["height"], 600.0));
            // An overlay on this PC: picked as a file, or typed as an address that starts with file://
            let own = set["is_local_file"].as_bool() == Some(true);
            if own || s(set, "url").starts_with("file:///") {
                let p = s(set, if own { "local_file" } else { "url" });
                if p.is_empty() {
                    return Err("No file was picked in OBS");
                }
                let (p, _) = file(p);
                return Ok(("browser", m(json!({ "opt": { "from": "file", "file": p }, "w": w as u32, "h": h as u32, "css": s(set, "css") })), Some((w, h))));
            }
            ("browser", m(json!({ "url": s(set, "url"), "w": w as u32, "h": h as u32, "css": s(set, "css") })), Some((w, h)))
        }
        "scene" | "group" => ("scene", m(json!({ "ref": s(x, "name") })), Some((f(&set["cx"], canvas.0), f(&set["cy"], canvas.1)))),
        _ => return Err("Orbyte has no source like it"),
    })
}
/// About how big OBS draws a text: it saves the font, not the result.
fn words(set: &Value) -> (f64, f64) {
    if set["extents"] == true {
        return (f(&set["extents_cx"], 100.0).max(1.0), f(&set["extents_cy"], 100.0).max(1.0));
    }
    let size = f(&set["font"]["size"], 36.0).clamp(4.0, 1000.0);
    let lines: Vec<&str> = s(set, "text").lines().collect();
    let long = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0).max(1) as f64;
    let edge = if set["outline"] == true { f(&set["outline_size"], 2.0) * 2.0 } else { 0.0 };
    (long * size * 0.52 + size * 0.3 + edge, lines.len().max(1) as f64 * size * 1.15 + edge)
}
fn first(l: &Value) -> Option<String> {
    l.as_array()?.iter().map(|x| s(x, "value")).find(|p| !p.is_empty()).map(str::to_string)
}

/// Picture filters, cropping, turning and flipping. Names of filters that can't come over go in `left`.
fn look(x: &Value, it: &Value, own: Option<(f64, f64)>, left: &mut Vec<String>) -> Map<String, Value> {
    let mut o = Map::new();
    let mut crop = ["left", "top", "right", "bottom"].map(|k| f(&it[format!("crop_{k}")], 0.0));
    for q in x["filters"].as_array().into_iter().flatten() {
        let v = &q["settings"];
        if q["enabled"].as_bool() == Some(false) {
            continue;
        }
        match kind_of(q).as_str() {
            "crop_filter" if v["relative"].as_bool().unwrap_or(true) => {
                for (c, k) in crop.iter_mut().zip(["left", "top", "right", "bottom"]) {
                    *c += f(&v[k], 0.0).max(0.0);
                }
            }
            k @ ("chroma_key_filter" | "color_key_filter") => {
                let green = match s(v, "key_color_type") { "blue" => "#0000ff", "magenta" => "#ff00ff", "red" => "#ff0000", _ => "#00ff00" };
                let c = if s(v, "key_color_type") == "custom" { hex(&v["key_color"]) } else { None };
                o.extend([("key".into(), json!(true)), ("kc".into(), json!(c.unwrap_or(green.into()))), ("ks".into(), json!((f(&v["similarity"], if k == "chroma_key_filter" { 400.0 } else { 80.0 }) / 10.0).clamp(0.0, 100.0))), ("kf".into(), json!((f(&v["smoothness"], 80.0) / 10.0).clamp(0.0, 100.0))), ("kp".into(), json!((f(&v["spill"], 100.0) / 10.0).clamp(0.0, 100.0)))]);
            }
            "color_filter" => {
                let c = f(&v["contrast"], 0.0);
                let op = f(&v["opacity"], 1.0);
                o.extend([("br".into(), json!((f(&v["brightness"], 0.0) * 100.0).clamp(-100.0, 100.0).round())), ("co".into(), json!((if c < 0.0 { 100.0 / (1.0 - c) } else { 100.0 + c * 100.0 }).clamp(0.0, 200.0).round())), ("sa".into(), json!((100.0 + f(&v["saturation"], 0.0) * 100.0).clamp(0.0, 200.0).round())), ("hu".into(), json!(f(&v["hue_shift"], 0.0).round())), ("op".into(), json!((if op > 1.0 { op } else { op * 100.0 }).clamp(0.0, 100.0).round()))]);
            }
            _ if AUDIO.contains(&kind_of(q).as_str()) => {}
            _ => left.push(s(q, "name").to_string()),
        }
    }
    if let (Some((w, h)), true) = (own, crop.iter().any(|c| *c > 0.0)) {
        o.insert("crop".into(), json!([crop[0] / w, crop[1] / h, crop[2] / w, crop[3] / h].map(|c| r1((c * 100.0).clamp(0.0, 90.0)))));
    }
    let turn = f(&it["rot"], 0.0);
    if turn != 0.0 {
        o.insert("rot".into(), json!(r1(turn)));
    }
    for (k, a) in [("fh", "x"), ("fv", "y")] {
        if f(&it["scale"][a], 1.0) < 0.0 {
            o.insert(k.into(), json!(true));
        }
    }
    o
}
const AUDIO: [&str; 14] = ["noise_suppress_filter", "noise_gate_filter", "compressor_filter", "limiter_filter", "gain_filter", "basic_eq_filter", "vst_filter", "expander_filter", "upward_compressor_filter", "invert_polarity_filter", "async_delay_filter", "noise_suppress_filter_rnnoise", "nvidia_audiofx_filter", "eq_filter"];

/// Where an item sits, in percent of the picture. `exact` says that `own` is its real size and not a guess.
fn place(it: &Value, own: Option<(f64, f64)>, exact: bool, canvas: (f64, f64)) -> [f64; 4] {
    let (px, py) = (f(&it["pos"]["x"], 0.0), f(&it["pos"]["y"], 0.0));
    let kind = f(&it["bounds_type"], 0.0) as i64;
    let boxed = (f(&it["bounds"]["x"], canvas.0), f(&it["bounds"]["y"], canvas.1));
    let (mut w, mut h) = if kind > 0 {
        boxed
    } else {
        // Text and pictures don't store their size, so guess something sensible.
        let (w, h) = own.unwrap_or((canvas.0 * 0.3, canvas.1 * 0.12));
        let (cw, ch) = (f(&it["crop_left"], 0.0) + f(&it["crop_right"], 0.0), f(&it["crop_top"], 0.0) + f(&it["crop_bottom"], 0.0));
        let (sx, sy) = if own.is_some() { (f(&it["scale"]["x"], 1.0).abs(), f(&it["scale"]["y"], 1.0).abs()) } else { (1.0, 1.0) };
        ((w - cw).max(1.0) * sx, (h - ch).max(1.0) * sy)
    };
    if w < 2.0 || h < 2.0 {
        (w, h) = canvas;
    }
    // Alignment bits: 1 left, 2 right, 4 top, 8 bottom, none is center.
    let a = it["align"].as_u64().unwrap_or(5);
    // From the point OBS holds it by to its middle, flipped and turned the way OBS does around that point.
    let flip = |k: &str| if f(&it["bounds_type"], 0.0) == 0.0 && f(&it["scale"][k], 1.0) < 0.0 { -1.0 } else { 1.0 };
    let dx = flip("x") * if a & 1 != 0 { w / 2.0 } else if a & 2 != 0 { -w / 2.0 } else { 0.0 };
    let dy = flip("y") * if a & 4 != 0 { h / 2.0 } else if a & 8 != 0 { -h / 2.0 } else { 0.0 };
    let (sin, cos) = f(&it["rot"], 0.0).to_radians().sin_cos();
    let (x, y) = (px + dx * cos - dy * sin - w / 2.0, py + dx * sin + dy * cos - h / 2.0);
    let mut r = [x, y, w, h];
    // In a box, OBS keeps the shape: fit inside (2), cover (3), to the width (4), to the height (5), or its own
    // size unless that's too big (6). 1 is stretch. Then it's lined up inside the box.
    if let (2..=6, true, Some((ow, oh))) = (kind, exact, own) {
        let ow = (ow - f(&it["crop_left"], 0.0) - f(&it["crop_right"], 0.0)).max(1.0);
        let oh = (oh - f(&it["crop_top"], 0.0) - f(&it["crop_bottom"], 0.0)).max(1.0);
        let (kw, kh) = (w / ow, h / oh);
        let k = match kind { 2 => kw.min(kh), 3 => kw.max(kh), 4 => kw, 5 => kh, _ => kw.min(kh).min(1.0) };
        let b = it["bounds_align"].as_u64().unwrap_or(0);
        let line = |room: f64, near: bool, far: bool| if near { 0.0 } else if far { room } else { room / 2.0 };
        r = [x + line(w - ow * k, b & 1 != 0, b & 2 != 0), y + line(h - oh * k, b & 4 != 0, b & 8 != 0), ow * k, oh * k];
    }
    [r1(r[0] / canvas.0 * 100.0), r1(r[1] / canvas.1 * 100.0), r1(r[2] / canvas.0 * 100.0), r1(r[3] / canvas.1 * 100.0)]
}

/// A first guess for the vertical picture: big things in the middle, the rest near where they were.
fn upright(kind: &str, l: [f64; 4]) -> [f64; 4] {
    if kind == "bg" || kind == "scene" {
        return FULL;
    }
    if l[2] > 80.0 && l[3] > 80.0 {
        return [0.0, 30.0, 100.0, 70.0];
    }
    let w = (l[2] * 1.8).clamp(10.0, 100.0);
    let h = w * (l[3] / l[2].max(0.1)) * 81.0 / 256.0;
    [r1((l[0] + l[2] / 2.0 - w / 2.0).clamp(0.0, 100.0 - w)), r1((l[1] + l[3] / 2.0 - h / 2.0).clamp(0.0, (100.0 - h).max(0.0))), r1(w), r1(h)]
}

/// One sound filter as an Orbyte effect, if there's one like it.
fn effect(q: &Value) -> Option<Value> {
    let (v, e) = (&q["settings"], q["enabled"].as_bool().unwrap_or(true));
    let (k, vals) = match s(q, "id").trim_end_matches("_v2") {
        "noise_suppress_filter" | "noise_suppress_filter_rnnoise" | "nvidia_audiofx_filter" => ("noise", vec![if s(v, "method") == "speex" { (-f(&v["suppress_level"], -30.0) * 5.0 / 3.0).clamp(10.0, 100.0).round() } else { 60.0 }]),
        // Orbyte's gate opens and closes at two levels, so an expander becomes a gentle one.
        "expander_filter" => ("gate", vec![f(&v["threshold"], -40.0), (f(&v["threshold"], -40.0) - 8.0).max(-60.0)]),
        "noise_gate_filter" => ("gate", vec![f(&v["open_threshold"], -26.0), f(&v["close_threshold"], -32.0)]),
        "compressor_filter" => ("comp", vec![f(&v["threshold"], -18.0), f(&v["ratio"], 10.0)]),
        "limiter_filter" => ("limit", vec![f(&v["threshold"], -6.0)]),
        "gain_filter" => ("gain", vec![f(&v["db"], 0.0)]),
        "basic_eq_filter" => ("eq", vec![f(&v["low"], 0.0), f(&v["mid"], 0.0), f(&v["high"], 0.0)]),
        _ => return None,
    };
    Some(json!({ "k": k, "on": e, "v": vals }))
}
fn effects(x: &Value) -> Vec<Value> {
    let mut out: Vec<Value> = x["filters"].as_array().into_iter().flatten().filter_map(effect).collect();
    let late = f(&x["sync"], 0.0) / 1e6;
    if late > 0.0 {
        out.push(json!({ "k": "sync", "on": true, "v": [late.min(1000.0).round()] }));
    }
    out
}

/// `tracks` says which of OBS's six tracks go to the stream, the Twitch VOD and the recording.
fn sound(x: &Value, tracks: [u64; 3]) -> Option<Value> {
    let (set, name) = (&x["settings"], s(x, "name"));
    let dev = Some(s(set, "device_id")).filter(|d| !d.is_empty()).unwrap_or("default");
    let (target, mic) = match s(x, "id") {
        "wasapi_input_capture" => (format!("in:{dev}"), true),
        "wasapi_output_capture" => (format!("out:{dev}"), false),
        "wasapi_process_output_capture" => (format!("app:{}", window(s(set, "window"))?.0.trim_start_matches("win:").split('|').next()?), false),
        _ => return None,
    };
    let v = f(&x["volume"], 1.0);
    let v = if v <= 0.0001 { 0.0 } else { (100.0 + 20.0 * v.log10() / 0.6).clamp(0.0, 100.0).round() };
    let on = x["mixers"].as_u64().unwrap_or(63);
    // "Monitor only" means you hear it and viewers don't.
    let alone = x["monitoring_type"].as_u64() == Some(1);
    let [live, vod, rec] = tracks.map(|t| (on & t != 0 && !alone) as u8);
    Some(json!({ "name": name, "target": target, "v": v, "mute": x["muted"].as_bool().unwrap_or(false), "mic": mic as u8, "fx": effects(x), "r": { "live": live, "vod": vod, "rec": rec } }))
}

/// Everything besides the scene collection.
#[derive(Default)]
pub struct Profile {
    pub basic: String,
    /// user.ini and global.ini, one after the other.
    pub app: String,
    pub service: Value,
    pub encoder: Value,
}

/// A value from an ini file. The first one that isn't empty wins.
pub fn ini<'a>(text: &'a str, section: &str, key: &str) -> Option<&'a str> {
    let mut on = false;
    for l in text.lines().map(|l| l.trim().trim_start_matches('\u{feff}')) {
        if let Some(n) = l.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            on = n == section;
        } else if let (true, Some((k, v))) = (on, l.split_once('=')) {
            if k.trim() == key && !v.trim().is_empty() {
                return Some(v.trim());
            }
        }
    }
    None
}

/// OBS's name for a key as Orbyte's: "Ctrl+Shift+F1".
fn key(b: &Value) -> Option<String> {
    let k = s(b, "key").strip_prefix("OBS_KEY_")?;
    let on = |m: &str| b[m].as_bool() == Some(true);
    let name = match k {
        _ if k.len() == 1 && k.bytes().all(|c| c.is_ascii_alphanumeric()) => k.to_string(),
        _ if k.strip_prefix('F').and_then(|n| n.parse::<u8>().ok()).is_some_and(|n| (1..=24).contains(&n)) => k.to_string(),
        "SPACE" => "Space".into(),
        "TAB" => "Tab".into(),
        "RETURN" => "Enter".into(),
        "INSERT" => "Insert".into(),
        "DELETE" => "Delete".into(),
        "HOME" => "Home".into(),
        "END" => "End".into(),
        "PAGEUP" => "PageUp".into(),
        "PAGEDOWN" => "PageDown".into(),
        "UP" => "ArrowUp".into(),
        "DOWN" => "ArrowDown".into(),
        "LEFT" => "ArrowLeft".into(),
        "RIGHT" => "ArrowRight".into(),
        _ => return None,
    };
    let mut o = String::new();
    for (m, n) in [("control", "Ctrl+"), ("alt", "Alt+"), ("shift", "Shift+"), ("command", "Win+")] {
        if on(m) {
            o += n;
        }
    }
    Some(o + &name)
}

/// The streaming site and key, shaped the way a site is saved.
pub fn site(v: &Value) -> Option<Value> {
    let (set, name) = (&v["settings"], s(&v["settings"], "service"));
    let k = s(set, "key").trim();
    if k.is_empty() {
        return None;
    }
    let low = name.to_lowercase();
    let url = s(set, "server");
    let kind = ["twitch", "youtube", "kick", "facebook", "tiktok"].into_iter().find(|n| low.starts_with(n)).unwrap_or(if low.starts_with("x (") || low.starts_with("twitter") { "x" } else { "custom" });
    let own = url.starts_with("rtmp://") || url.starts_with("rtmps://");
    if kind == "custom" && !own {
        return None;
    }
    let mut o = json!({ "id": if kind == "custom" { "" } else { kind }, "kind": kind, "key": k, "name": if kind != "custom" { "" } else if name.is_empty() { "From OBS" } else { name } });
    if own && !["twitch", "youtube", "facebook"].contains(&kind) {
        o["url"] = json!(url);
    }
    Some(o)
}

/// Size, frame rate, bitrate, keyframes and encoder.
fn video(p: &Profile, canvas: (f64, f64)) -> Value {
    let get = |a: &str, b: &str| ini(&p.basic, a, b);
    let n = |a: &str, b: &str| get(a, b).and_then(|v| v.parse::<f64>().ok());
    let advanced = get("Output", "Mode") == Some("Advanced");
    let (w, h) = (n("Video", "OutputCX").unwrap_or(canvas.0), n("Video", "OutputCY").unwrap_or(canvas.1));
    let fps = match n("Video", "FPSType").unwrap_or(0.0) as u32 {
        1 => n("Video", "FPSInt"),
        2 => n("Video", "FPSNum").zip(n("Video", "FPSDen")).map(|(a, b)| a / b.max(1.0)),
        _ => get("Video", "FPSCommon").and_then(|v| v.split(' ').next()?.parse().ok()),
    };
    let rate = if advanced { p.encoder["bitrate"].as_f64() } else { n("SimpleOutput", "VBitrate") };
    let enc = if advanced { get("AdvOut", "Encoder") } else { get("SimpleOutput", "StreamEncoder") }.unwrap_or("").to_lowercase();
    json!({
        "res": format!("{} × {}", w as u32 & !1, h as u32 & !1), "fps": fps.map(|f| if f > 90.0 { "120" } else if f > 45.0 { "60" } else { "30" }),
        "rate": rate.map(|r| (r / 500.0).round().clamp(2.0, 120.0) / 2.0), "kf": p.encoder["keyint_sec"].as_u64().filter(|k| advanced && (1..=4).contains(k)),
        "cpu": enc.contains("x264"), "codec": if enc.contains("av1") { "AV1" } else if enc.contains("hevc") || enc.contains("h265") { "HEVC" } else { "H.264" },
    })
}

/// Which tracks go where, as OBS's bit masks: stream, Twitch VOD, recording.
fn tracks(p: &Profile) -> [u64; 3] {
    let n = |k: &str| ini(&p.basic, "AdvOut", k).and_then(|v| v.parse::<u64>().ok());
    if ini(&p.basic, "Output", "Mode") != Some("Advanced") {
        return [1, 1, 1];
    }
    let live = 1 << (n("TrackIndex").unwrap_or(1).clamp(1, 6) - 1);
    let vod = if ini(&p.basic, "AdvOut", "VodTrackEnabled") == Some("true") { 1 << (n("VodTrackIndex").unwrap_or(2).clamp(1, 6) - 1) } else { live };
    [live, vod, n("RecTracks").filter(|t| *t > 0).unwrap_or(1)]
}

/// Returns `{name, scene, scenes, ch, set, keys, docks, trans, left}` for the interface.
pub fn import(d: &Value, p: &Profile, find: Look) -> Result<Value, String> {
    // Newer versions of OBS say which canvas size the positions are for.
    let own = Some((f(&d["resolution"]["x"], 0.0), f(&d["resolution"]["y"], 0.0))).filter(|(w, h)| *w >= 100.0 && *h >= 100.0);
    let canvas = own.or(canvas(&p.basic)).unwrap_or((1920.0, 1080.0));
    let all: Vec<&Value> = d["sources"].as_array().into_iter().flatten().chain(d["groups"].as_array().into_iter().flatten()).collect();
    if all.is_empty() {
        return Err("That file isn't an OBS scene collection".into());
    }
    let by: HashMap<&str, &Value> = all.iter().map(|x| (s(x, "name"), *x)).collect();
    // Scenes in the order OBS shows them, then groups (they become scenes too).
    let mut names: Vec<&str> = d["scene_order"].as_array().into_iter().flatten().map(|x| s(x, "name")).filter(|n| by.contains_key(n)).collect();
    for x in &all {
        if ["scene", "group"].contains(&s(x, "id")) && !names.contains(&s(x, "name")) {
            names.push(s(x, "name"));
        }
    }
    let id = |n: &str| names.iter().position(|x| *x == n).map(|i| format!("obs{i}"));
    let mix = tracks(p);
    let mut left: BTreeMap<String, String> = BTreeMap::new();
    let mut scenes = vec![];
    for (i, n) in names.iter().enumerate() {
        let x = by[n];
        let canvas = if s(x, "id") == "group" { (f(&x["settings"]["cx"], canvas.0).max(1.0), f(&x["settings"]["cy"], canvas.1).max(1.0)) } else { canvas };
        let mut src = vec![];
        for it in x["settings"]["items"].as_array().into_iter().flatten() {
            // What's in a group is listed again beside it, for old versions of OBS.
            if it["group_item_backup"] == true {
                continue;
            }
            let name = s(it, "name");
            let Some(o) = by.get(name) else { continue };
            if sound(o, mix).is_some() {
                continue;
            }
            let mut note = None;
            let (kind, mut m, own) = match source(o, canvas, find, &mut note) {
                Ok(g) => g,
                Err(why) => {
                    left.insert(name.to_string(), why.into());
                    continue;
                }
            };
            if kind == "scene" {
                m.insert("ref".into(), json!(id(name)));
            }
            let mut lost = vec![];
            let dress = look(o, it, own, &mut lost);
            if !lost.is_empty() {
                left.insert(name.to_string(), format!("Came over without {}", lost.join(", ")));
            }
            if kind_of(o) == "slideshow" {
                left.insert(name.to_string(), "Shows the first picture only".into());
            }
            if !dress.is_empty() {
                m.insert("look".into(), Value::Object(dress));
            }
            if let Some(n) = note {
                left.insert(name.to_string(), n);
            }
            let exact = ["image", "browser", "bg"].contains(&kind) || kind == "video" && own != Some(canvas);
            let l = place(it, own, exact, canvas);
            m.extend(json!({ "type": kind, "name": name, "on": it["visible"].as_bool().unwrap_or(true), "l": l, "v": upright(kind, l) }).as_object().cloned().unwrap());
            src.push(Value::Object(m));
        }
        scenes.push(json!({ "id": format!("obs{i}"), "name": n, "c": COLORS[i % 6], "src": src }));
    }
    // A sound that's part of a scene only plays there, and in scenes that show that one.
    let mut heard: HashMap<&str, HashSet<usize>> = HashMap::new();
    for (i, n) in names.iter().enumerate() {
        let (mut todo, mut seen) = (vec![*n], HashSet::new());
        while let Some(n) = todo.pop() {
            if !seen.insert(n) {
                continue;
            }
            for it in by.get(n).and_then(|x| x["settings"]["items"].as_array()).into_iter().flatten().filter(|it| it["visible"] != false) {
                let name = s(it, "name");
                heard.entry(name).or_default().insert(i);
                if by.get(name).is_some_and(|o| ["scene", "group"].contains(&s(o, "id"))) && !seen.contains(name) {
                    todo.push(name);
                }
            }
        }
    }
    let global = ["DesktopAudioDevice1", "DesktopAudioDevice2", "AuxAudioDevice1", "AuxAudioDevice2", "AuxAudioDevice3", "AuxAudioDevice4"];
    let mut ch: Vec<Value> = global.iter().filter_map(|k| sound(&d[*k], mix)).collect();
    for x in &all {
        let Some(mut c) = sound(x, mix) else { continue };
        let Some(on) = heard.get(s(x, "name")) else { continue };
        if on.len() < names.len() {
            let mut l: Vec<_> = on.iter().copied().collect();
            l.sort();
            c["only"] = json!(l.iter().map(|i| format!("obs{i}")).collect::<Vec<_>>());
        }
        ch.push(c);
    }
    for x in global.iter().map(|k| &d[*k]).chain(all.iter().copied()).filter(|x| sound(x, mix).is_some()) {
        let mut why = vec![];
        let lost: Vec<_> = x["filters"].as_array().into_iter().flatten().filter(|q| effect(q).is_none()).map(|q| s(q, "name")).collect();
        if !lost.is_empty() {
            why.push(format!("Came over without {}", lost.join(", ")));
        }
        if x["push-to-talk"] == true {
            why.push("Push to talk isn't in Orbyte yet, so this is always on".into());
        }
        if (f(&x["balance"], 0.5) - 0.5).abs() > 0.02 {
            why.push("Left and right balance isn't in Orbyte yet".into());
        }
        if !why.is_empty() {
            left.insert(s(x, "name").to_string(), why.join(". "));
        }
    }

    // Hotkeys: scenes and the mic are in the collection, the rest in the profile.
    let mut keys: Vec<(String, String)> = vec![];
    let mut add = |a: String, b: &Value| {
        for b in b.as_array().into_iter().flatten().filter(|b| !s(b, "key").is_empty()) {
            match key(b) {
                Some(k) if !keys.iter().any(|x| x.0 == a || x.1 == k) => return keys.push((a, k)),
                Some(_) => return,
                None => drop(left.insert(format!("Hotkey {}", s(b, "key").trim_start_matches("OBS_KEY_").to_lowercase()), "Number pad, mouse and symbol keys can't be hotkeys".into())),
            }
        }
    };
    for (i, n) in names.iter().enumerate() {
        add(format!("scene:obs{i}"), &by[n]["hotkeys"]["OBSBasic.SelectScene"]);
    }
    for x in global.iter().map(|k| &d[*k]).chain(all.iter().copied()).filter(|x| s(x, "id") == "wasapi_input_capture") {
        add("mute".into(), &x["hotkeys"]["libobs.mute"]);
    }
    for (o, a) in [("OBSBasic.StartStreaming", "stream"), ("OBSBasic.StopStreaming", "stream"), ("OBSBasic.StartRecording", "record"), ("OBSBasic.StopRecording", "record"), ("OBSBasic.PauseRecording", "pause"), ("OBSBasic.UnpauseRecording", "pause"), ("OBSBasic.TogglePreviewProgram", "studio"), ("OBSBasic.EnablePreviewProgram", "studio"), ("OBSBasic.Transition", "take"), ("ReplayBuffer", "clip")] {
        let v: Value = ini(&p.basic, "Hotkeys", o).and_then(|t| serde_json::from_str(t).ok()).unwrap_or_default();
        add(a.into(), &v[if o == "ReplayBuffer" { "ReplayBuffer.Save" } else { "bindings" }]);
    }

    let tr = d["transitions"].as_array().into_iter().flatten().find(|t| s(t, "name") == s(d, "current_transition")).map_or(s(d, "current_transition"), |t| s(t, "id"));
    let trans = match tr {
        "cut_transition" | "Cut" => "cut",
        "swipe_transition" | "slide_transition" => "slide",
        "fade_to_color_transition" => "black",
        "wipe_transition" => "wipe",
        "obs_stinger_transition" => {
            left.insert(s(d, "current_transition").to_string(), "Stingers need adding again in Transition settings".into());
            "fade"
        }
        _ => "fade",
    };
    let docks: Vec<Value> = ini(&p.app, "BasicWindow", "ExtraBrowserDocks").and_then(|t| serde_json::from_str::<Value>(t).or_else(|_| serde_json::from_str(&t.trim_matches('"').replace("\\\"", "\""))).ok()).and_then(|v| v.as_array().cloned()).unwrap_or_default().iter().filter(|x| s(x, "url").starts_with("https://")).map(|x| json!({ "name": s(x, "title"), "src": s(x, "url") })).collect();
    let now = id(s(d, "current_scene")).or(id(s(d, "current_program_scene"))).unwrap_or("obs0".into());
    let left: Vec<Value> = left.iter().map(|(n, w)| json!({ "n": n, "why": w })).collect();
    Ok(json!({
        "name": s(d, "name"), "scene": now, "scenes": scenes, "ch": ch, "left": left, "docks": docks, "trans": trans, "transMs": f(&d["transition_duration"], 300.0),
        "keys": keys.iter().map(|(a, k)| json!({ "a": a, "k": k })).collect::<Vec<_>>(), "set": if p.basic.is_empty() { Value::Null } else { video(p, canvas) },
    }))
}

/// "BaseCX=2560" from an OBS profile's basic.ini.
pub fn canvas(text: &str) -> Option<(f64, f64)> {
    let get = |k: &str| ini(text, "Video", k)?.parse::<f64>().ok();
    Some((get("BaseCX")?, get("BaseCY")?)).filter(|(w, h)| *w >= 100.0 && *h >= 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn here(p: &str) -> Option<Found> {
        Some(Found { path: p.into(), ..Default::default() })
    }
    #[test]
    fn brings_scenes_and_sounds_over() {
        let d = json!({ "name": "Main", "current_scene": "Game", "scene_order": [{ "name": "Game" }, { "name": "BRB" }],
          "AuxAudioDevice1": { "id": "wasapi_input_capture", "name": "Mic/Aux", "volume": 0.5011872, "muted": false, "sync": 80000000, "settings": { "device_id": "default" },
            "filters": [{ "id": "noise_suppress_filter_v2", "enabled": true, "settings": {} }, { "id": "vst_filter" }] },
          "sources": [
            { "id": "scene", "name": "Game", "settings": { "items": [
              { "name": "CS2", "visible": true, "pos": { "x": 0, "y": 0 }, "scale": { "x": 1, "y": 1 }, "bounds_type": 0, "align": 5 },
              { "name": "Cam", "visible": true, "pos": { "x": 1920, "y": 1080 }, "scale": { "x": 0.25, "y": 0.25 }, "bounds_type": 0, "align": 10 },
              { "name": "Alerts", "visible": false, "pos": { "x": 960, "y": 0 }, "scale": { "x": 1, "y": 1 }, "bounds_type": 0, "align": 4 },
              { "name": "Intro", "visible": true, "pos": { "x": 0, "y": 0 } } ] } },
            { "id": "scene", "name": "BRB", "settings": { "items": [ { "name": "Game", "visible": true, "pos": { "x": 0, "y": 0 }, "bounds_type": 2, "bounds": { "x": 960, "y": 540 }, "align": 5 },
              { "name": "Red", "visible": true, "pos": { "x": 0, "y": 0 }, "scale": { "x": 1, "y": 1 }, "align": 5 } ] } },
            { "id": "game_capture", "name": "CS2", "settings": { "window": "Counter-Strike 2:SDL_app:cs2.exe" } },
            { "id": "dshow_input", "name": "Cam", "settings": { "video_device_id": "HD Cam:\\\\?\\usb#22vid_1#22x" } },
            { "id": "browser_source", "name": "Alerts", "settings": { "url": "https://example.com/a", "width": 400, "height": 200 } },
            { "id": "color_source", "versioned_id": "color_source_v3", "name": "Red", "settings": { "color": 4278190335u32, "width": 1920, "height": 1080 } },
            { "id": "ffmpeg_source", "name": "Intro", "settings": {} } ] });
        let v = import(&d, &Profile::default(), &here).unwrap();
        let g = &v["scenes"][0]["src"];
        assert_eq!((g[0]["target"].as_str().unwrap(), g[0]["l"].clone()), ("win:cs2.exe|SDL_app|Counter-Strike 2", json!([0.0, 0.0, 100.0, 100.0])));
        assert_eq!((g[1]["target"].as_str().unwrap(), g[1]["l"].clone()), ("cam:\\\\?\\usb#vid_1#x", json!([75.0, 75.0, 25.0, 25.0])));
        assert_eq!((g[2]["on"].as_bool(), g[2]["l"][0].as_f64(), g[2]["w"].as_u64()), (Some(false), Some(39.58), Some(400)));
        assert_eq!(v["scenes"][1]["src"][0]["ref"], "obs0");
        assert_eq!(v["scenes"][1]["src"][1]["hue"], "#ff0000");
        assert_eq!((v["left"][0]["n"].as_str(), v["left"].as_array().unwrap().len()), (Some("Intro"), 2)); // and the mic's VST
        assert_eq!((v["ch"][0]["v"].as_f64(), v["ch"][0]["fx"].as_array().unwrap().len()), (Some(90.0), 2));
        // and the engine understands the result
        let st: crate::state::State = serde_json::from_value(json!({ "scene": "obs1", "scenes": v["scenes"] })).unwrap();
        assert!(st.quads("obs1", false).len() >= 3 && st.pages().len() == 1);
        assert_eq!(canvas("[Video]\nBaseCX=2560\r\nBaseCY=1440\n"), Some((2560.0, 1440.0)));
        assert!(import(&json!({}), &Profile::default(), &here).is_err());
    }

    #[test]
    fn overlays_land_where_they_were() {
        let item = |n: &str, more: Value| {
            let mut o = json!({ "name": n, "visible": true, "pos": { "x": 0, "y": 0 }, "scale": { "x": 1, "y": 1 }, "align": 5 });
            o.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
            o
        };
        let d = json!({ "name": "O", "current_scene": "S", "resolution": { "x": 1920, "y": 1080 }, "scene_order": [{ "name": "S" }], "sources": [
            { "id": "image_source", "name": "Frame", "settings": { "file": "C:/o/frame.png" } },
            { "id": "image_source", "name": "Logo", "settings": { "file": "C:/o/logo.png" } },
            { "id": "image_source", "name": "Gone", "settings": { "file": "C:/o/gone.png" } },
            { "id": "image_source", "name": "Empty", "settings": {} },
            { "id": "browser_source", "name": "Page", "settings": { "url": "file:///C:/o/page.html", "width": 960, "height": 540 } },
            { "id": "ffmpeg_source", "name": "Loop", "settings": { "is_local_file": true, "local_file": "C:/o/loop.webm", "looping": true } },
            { "id": "text_gdiplus", "name": "Title", "settings": { "text": "Now playing", "font": { "size": 100 } } },
            { "id": "scene", "name": "S", "settings": { "items": [
              item("Frame", json!({})),
              item("Logo", json!({ "pos": { "x": 1920, "y": 1080 }, "align": 10, "scale": { "x": 0.5, "y": 0.5 } })),
              item("Logo", json!({ "bounds_type": 2, "bounds": { "x": 960, "y": 540 }, "bounds_align": 0 })),
              item("Logo", json!({ "bounds_type": 2, "bounds": { "x": 960, "y": 540 }, "bounds_align": 9 })),
              item("Logo", json!({ "bounds_type": 1, "bounds": { "x": 960, "y": 540 } })),
              item("Logo", json!({ "crop_left": 100 })),
              item("Page", json!({ "pos": { "x": 960, "y": 540 } })),
              item("Loop", json!({})),
              item("Title", json!({ "scale": { "x": 0.5, "y": 0.5 } })),
              item("Gone", json!({ "group_item_backup": true })),
              item("Gone", json!({})), item("Empty", json!({})) ] } } ] });
        let find = |p: &str| {
            let (path, moved, size) = match p.rsplit('/').next().unwrap() {
                "frame.png" => (p, false, (1920.0, 1080.0)),
                "logo.png" => ("D:/new/logo.png", true, (400.0, 400.0)),
                "loop.webm" => (p, false, (640.0, 360.0)),
                "page.html" => return Some(Found { path: "C:/o/page.html".into(), ..Default::default() }),
                _ => return None,
            };
            Some(Found { path: path.into(), moved, size: Some(size) })
        };
        let v = import(&d, &Profile { basic: "[Video]\nBaseCX=1280\nBaseCY=720\n".into(), ..Default::default() }, &find).unwrap();
        let g = v["scenes"][0]["src"].as_array().unwrap();
        let at = |i: usize| g[i]["l"].clone();
        assert_eq!(g.len(), 10);
        assert_eq!(at(0), json!([0.0, 0.0, 100.0, 100.0])); // it used to be a guess
        assert_eq!((g[1]["path"].as_str(), at(1)), (Some("D:/new/logo.png"), json!([89.58, 81.48, 10.42, 18.52])));
        assert_eq!(at(2), json!([10.94, 0.0, 28.13, 50.0])); // fitted, in the middle of its box
        assert_eq!(at(3), json!([0.0, 0.0, 28.13, 50.0]));
        assert_eq!(at(4), json!([0.0, 0.0, 50.0, 50.0]));
        assert_eq!((at(5), g[5]["look"]["crop"].clone()), (json!([0.0, 0.0, 15.63, 37.04]), json!([25.0, 0.0, 0.0, 0.0])));
        assert_eq!((&g[6]["opt"], at(6)), (&json!({ "from": "file", "file": "C:/o/page.html" }), json!([50.0, 50.0, 50.0, 50.0])));
        assert_eq!(at(7), json!([0.0, 0.0, 33.33, 33.33]));
        assert!((g[8]["l"][2].as_f64().unwrap() - 15.7).abs() < 0.3 && (g[8]["l"][3].as_f64().unwrap() - 5.32).abs() < 0.1, "{}", g[8]["l"]);
        let why = |n: &str| v["left"].as_array().unwrap().iter().find(|x| x["n"] == n).map(|x| x["why"].as_str().unwrap().to_string());
        assert_eq!(why("Gone").as_deref(), Some("Its file is missing: C:/o/gone.png"));
        assert_eq!((why("Logo").as_deref(), why("Empty").as_deref(), why("Frame")), (Some("Its file had moved. Using D:/new/logo.png"), Some("No picture was picked in OBS"), None));
    }

    #[test]
    fn brings_the_rest_over() {
        let k = |k: &str| json!([{ "key": k, "control": true }]);
        let d = json!({ "name": "Full", "current_scene": "Game", "current_transition": "Slide", "transition_duration": 450, "transitions": [{ "name": "Slide", "id": "slide_transition" }],
          "DesktopAudioDevice1": { "id": "wasapi_output_capture", "name": "Desktop", "mixers": 5, "settings": {} },
          "AuxAudioDevice1": { "id": "wasapi_input_capture", "name": "Mic", "mixers": 255, "push-to-talk": true, "hotkeys": { "libobs.mute": k("OBS_KEY_M") }, "settings": {} },
          "sources": [
            { "id": "scene", "name": "Game", "hotkeys": { "OBSBasic.SelectScene": k("OBS_KEY_F1") }, "settings": { "items": [
              { "name": "Cam", "pos": { "x": 0, "y": 0 }, "scale": { "x": -1, "y": 1 }, "rot": 0, "align": 5, "crop_left": 192 }, { "name": "Music" }, { "name": "Clip", "bounds_type": 2, "bounds": { "x": 1920, "y": 1080 } } ] } },
            { "id": "scene", "name": "Chat", "hotkeys": { "OBSBasic.SelectScene": k("OBS_KEY_NUM1") }, "settings": { "items": [{ "name": "Cam", "pos": { "x": 960, "y": 540 }, "scale": { "x": 0.5, "y": 0.5 }, "rot": 90, "align": 5 }] } },
            { "id": "scene", "name": "Both", "settings": { "items": [{ "name": "Game" }] } },
            { "id": "dshow_input", "name": "Cam", "settings": { "video_device_id": "a:b" }, "filters": [{ "id": "chroma_key_filter", "versioned_id": "chroma_key_filter_v2", "name": "Key", "settings": { "similarity": 300 } }, { "id": "mask_filter", "name": "Round mask", "settings": {} }] },
            { "id": "wasapi_process_output_capture", "name": "Music", "settings": { "window": "Spotify:Chrome:Spotify.exe" } },
            { "id": "wasapi_input_capture", "name": "Unused", "settings": {} },
            { "id": "ffmpeg_source", "name": "Clip", "settings": { "local_file": "C:/a.mp4", "looping": true } } ] });
        let p = Profile {
            basic: "[General]\nName=Main\n[Output]\nMode=Advanced\n[AdvOut]\nEncoder=obs_nvenc_h264_tex\nTrackIndex=1\nVodTrackEnabled=true\nVodTrackIndex=2\nRecTracks=5\n[Video]\nBaseCX=1920\nBaseCY=1080\nOutputCX=1664\nOutputCY=936\nFPSCommon=60\n[Hotkeys]\nOBSBasic.StartStreaming={\"bindings\":[{\"key\":\"OBS_KEY_F9\",\"shift\":true}]}\nReplayBuffer={\"ReplayBuffer.Save\":[{\"key\":\"OBS_KEY_F10\"}]}\n".into(),
            app: "[BasicWindow]\nExtraBrowserDocks=[{\"title\":\"Chat\",\"url\":\"https://example.com/c\"},{\"title\":\"File\",\"url\":\"file:///x\"}]\n".into(),
            encoder: json!({ "bitrate": 6000, "keyint_sec": 2 }), service: Value::Null,
        };
        let v = import(&d, &p, &here).unwrap();
        let cam = &v["scenes"][0]["src"][0];
        assert_eq!((cam["look"]["crop"][0].as_f64(), cam["look"]["fh"].as_bool(), cam["look"]["ks"].as_f64()), (Some(10.0), Some(true), Some(30.0)));
        assert_eq!(cam["l"], json!([-90.0, 0.0, 90.0, 100.0])); // a flipped item hangs off the other side of its corner
        // turned a quarter around its corner: 960 x 540 becomes 540 wide, left of that point
        assert_eq!(v["scenes"][1]["src"][0]["l"], json!([10.94, 69.44, 50.0, 50.0]));
        assert_eq!((v["scenes"][0]["src"][1]["type"].as_str(), v["scenes"][0]["src"][1]["opt"]["loop"].as_bool()), (Some("video"), Some(true)));
        let ch = v["ch"].as_array().unwrap();
        assert_eq!(ch.iter().map(|c| c["name"].as_str().unwrap()).collect::<Vec<_>>(), ["Desktop", "Mic", "Music"]);
        assert_eq!((ch[0]["r"].clone(), ch[2]["only"].clone()), (json!({ "live": 1, "vod": 0, "rec": 1 }), json!(["obs0", "obs2"])));
        assert_eq!(v["set"], json!({ "res": "1664 × 936", "fps": "60", "rate": 6.0, "kf": 2, "cpu": false, "codec": "H.264" }));
        assert_eq!(v["keys"], json!([{ "a": "scene:obs0", "k": "Ctrl+F1" }, { "a": "mute", "k": "Ctrl+M" }, { "a": "stream", "k": "Shift+F9" }, { "a": "clip", "k": "F10" }]));
        assert_eq!((v["trans"].as_str(), v["transMs"].as_f64(), v["docks"].clone()), (Some("slide"), Some(450.0), json!([{ "name": "Chat", "src": "https://example.com/c" }])));
        assert_eq!(v["left"].as_array().unwrap().iter().map(|x| x["n"].as_str().unwrap()).collect::<Vec<_>>(), ["Cam", "Hotkey num1", "Mic"]);
        let st: crate::state::State = serde_json::from_value(json!({ "scene": "obs0", "scenes": v["scenes"], "ch": v["ch"] })).unwrap();
        assert!(st.scenes[0].src[0].look.key && st.quads("obs0", false).len() == 1); // the flipped camera is off the edge
        // the key is only for the site it belongs to
        let s = site(&json!({ "type": "rtmp_common", "settings": { "service": "Twitch", "key": " live_1 ", "server": "auto" } })).unwrap();
        assert_eq!((s["kind"].as_str(), s["key"].as_str(), s["url"].is_null()), (Some("twitch"), Some("live_1"), true));
        assert_eq!(site(&json!({ "settings": { "server": "rtmp://a/b", "key": "k" } })).unwrap()["kind"], "custom");
        assert!(site(&json!({ "settings": { "service": "Twitch" } })).is_none());
    }
}
