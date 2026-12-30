//! `orbyte.exe --selftest`: checks each part on this PC and opens a plain report.
use crate::app::{logger, open, stamp, videos};
use crate::capture::{self, ScreenCapture, winrt_device};
use crate::encoder::{Encoder, Settings};
use crate::gpu::{Gpu, Pic};
use crate::tracks::{RecTrack, Shape, Track};
use crate::{audio, studio};
use orbyte_core::codec::Codec;
use orbyte_core::state::Quad;
use orbyte_core::{aac::Aac, mixer::PRIME};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub fn run() {
    studio::media_start();
    let mut r = vec![format!("Orbyte {} self-test", env!("CARGO_PKG_VERSION")), String::new()];
    let mut say = |ok: bool, what: &str, note: String| r.push(format!("{}  {what}{}{note}", if ok { "OK  " } else { "FAIL" }, if note.is_empty() { "" } else { ": " }));
    match Gpu::new() {
        Err(e) => say(false, "Graphics card", format!("{e:?}")),
        Ok(g) => {
            say(true, "Graphics card", g.name());
            draw(&g, &mut say);
            shapes(&g, &mut say);
            if [0x10de, 0x1002].contains(&g.vendor()) {
                encode(&g, "Direct encoding", true, true, &mut say);
            }
            encode(&g, "Graphics card encoder", true, false, &mut say);
            encode(&g, "Processor encoder", false, false, &mut say);
            screens(&g, &mut say);
            page(&g, &mut say);
            replay(&g, &mut say);
            speeds(&g, &mut say);
        }
    }
    let cams = capture::cameras();
    say(true, "Cameras", if cams.is_empty() { "none found".into() } else { cams.iter().map(|c| c.name.clone()).collect::<Vec<_>>().join(", ") });
    for (id, name) in [("in:default", "Microphone"), ("out:default", "Desktop sound")] {
        let c = audio::Capture::new(id);
        std::thread::sleep(Duration::from_millis(1200));
        let mut b = vec![f32::NAN; PRIME];
        c.feed.lock().unwrap().pull(&mut b);
        let e = c.error.lock().unwrap().clone();
        let got = !b[0].is_nan();
        say(e.is_none(), name, e.unwrap_or_else(|| if got { "sound is arriving".into() } else { "connected, but quiet right now".into() }));
    }
    let apps = audio::list_apps();
    say(true, "Apps with sound", if apps.is_empty() { "none open".into() } else { apps.iter().map(|a| a.name.clone()).collect::<Vec<_>>().join(", ") });
    r.push(String::new());
    r.push("Test videos are in your Videos\\Orbyte folder. Play them: you should see moving colored bars.".into());
    r.push("If something says FAIL, send this file to support.".into());
    let p = videos().join("Orbyte self-test.txt");
    let _ = std::fs::create_dir_all(videos());
    let _ = std::fs::write(&p, r.join("\r\n"));
    open(&p.to_string_lossy());
}

fn bar(hue: &str, x: f32, w: f32) -> Quad {
    Quad { source: "s".into(), kind: "bg".into(), target: String::new(), hue: hue.into(), rect: [x, 0.0, w, 1.0], clip: [0.0, 0.0, 1.0, 1.0], look: Default::default(), mask: None }
}

fn draw(g: &Gpu, say: &mut impl FnMut(bool, &str, String)) {
    let go = || -> windows::core::Result<Vec<u8>> {
        let t = g.target(64, 64)?;
        g.scene(&t, &[bar("#ff0000", 0.0, 0.5), bar("#0000ff", 0.5, 0.5)], &HashMap::new());
        g.read(&t)
    };
    match go() {
        Ok(p) => {
            let at = |x: usize| &p[(32 * 64 + x) * 4..][..3];
            let ok = at(10) == [0, 0, 255] && at(50) == [255, 0, 0]; // BGR
            say(ok, "Drawing", if ok { String::new() } else { format!("wrong colors {:?} {:?}", at(10), at(50)) });
        }
        Err(e) => say(false, "Drawing", format!("{e:?}")),
    }
}

/// A round picture with a border: background in the corner, border at the edge, picture inside.
fn shapes(g: &Gpu, say: &mut impl FnMut(bool, &str, String)) {
    let look = orbyte_core::look::Look { shape: orbyte_core::look::Shape::Circle, bw: 80.0, ..Default::default() };
    let go = || -> windows::core::Result<Vec<u8>> {
        let t = g.target(108, 108)?;
        g.scene(&t, &[bar("#0000ff", 0.0, 1.0), Quad { look: look.clone(), ..bar("#ff0000", 0.0, 1.0) }], &HashMap::new());
        g.read(&t)
    };
    match go() {
        Ok(p) => {
            let at = |x: usize, y: usize| [p[(y * 108 + x) * 4], p[(y * 108 + x) * 4 + 1], p[(y * 108 + x) * 4 + 2]];
            let got = [at(3, 3), at(54, 4), at(54, 54)];
            let ok = got == [[255, 0, 0], [255, 255, 255], [0, 0, 255]];
            say(ok, "Shapes and borders", if ok { String::new() } else { format!("wrong colors {got:?}") });
        }
        Err(e) => say(false, "Shapes and borders", format!("{e:?}")),
    }
}

fn encode(g: &Gpu, what: &str, hardware: bool, direct: bool, say: &mut impl FnMut(bool, &str, String)) {
    let go = || -> Result<String, String> {
        let sp = Shape { w: 1920, h: 1080, fps: 60, kbps: 6000 };
        let mut aac = Aac::new(160)?;
        let path = videos().join(format!("{} test {}.mp4", stamp(), what.to_lowercase()));
        let track = Arc::new(Mutex::new(Track { rec: Some(RecTrack::new(path, sp, &aac.asc, vec![]).map_err(|e| e.to_string())?), ..Default::default() }));
        let count = Arc::new(Mutex::new((0u32, 0usize)));
        let (t2, c2, asc) = (track.clone(), count.clone(), aac.asc.clone());
        let e = Encoder::new(
            g,
            Settings { w: sp.w, h: sp.h, fps: sp.fps, kbps: sp.kbps, hardware, direct, codec: Codec::H264, key_secs: 2, bframes: 0, effort: None },
            Box::new(move |us, f| {
                let mut c = c2.lock().unwrap();
                *c = (c.0 + 1, c.1 + f.data.len());
                t2.lock().unwrap().video(us, &f, Codec::H264, sp, &asc);
            }),
            logger(),
        )
        .map_err(|e| format!("{e:?}"))?;
        if e.direct != direct {
            return Err("it didn't work, so Windows does it instead. The log says why".into());
        }
        let name = e.name.clone();
        let pic = g.target(sp.w, sp.h).map_err(|e| format!("{e:?}"))?;
        let t0 = Instant::now();
        const N: u64 = 180;
        for i in 0..N {
            let x = (i % 120) as f32 / 120.0;
            g.scene(&pic, &[bar("#1b375b", 0.0, 1.0), bar("#2f7bff", x, 0.1), bar("#e8b931", 1.0 - x, 0.05)], &HashMap::new());
            let us = i * 1_000_000 / 60;
            e.frame(g, &pic, us).map_err(|e| format!("{e:?}"))?;
            let tone: Vec<f32> = (0..800).flat_map(|n| [((i * 800 + n) as f32 * 0.0576).sin() * 0.1; 2]).collect();
            for f in aac.push(&tone) {
                track.lock().unwrap().rec_audio(us, &f);
            }
            std::thread::sleep((t0 + Duration::from_micros(us)).saturating_duration_since(Instant::now()));
        }
        let skipped = e.skipped.load(std::sync::atomic::Ordering::Relaxed);
        drop(e);
        let rec = track.lock().unwrap().rec.take();
        rec.unwrap().finish().map_err(|e| e.to_string())?;
        let (n, bytes) = *count.lock().unwrap();
        if n < N as u32 * 8 / 10 {
            return Err(format!("{name} made only {n} of {N} frames"));
        }
        Ok(format!("{name}, {n} of {N} frames, {} skipped, {:.1} Mbps", skipped, bytes as f64 * 8.0 / 3.0 / 1e6))
    };
    match go() {
        Ok(n) if hardware && n.starts_with("Processor") => say(false, what, "none found, the processor will be used instead".into()),
        Ok(n) => say(true, what, n),
        Err(e) => say(false, what, e),
    }
}

/// Processor time for a frame. The graphics card does the rest, so this is often next to nothing.
fn took(ms: f64) -> String {
    if ms < 0.1 { "under 0.1 ms of processor time".into() } else { format!("{ms:.1} ms of processor time") }
}

/// Which sizes this graphics card can make at 60 fps, and whether B-frames come out right. Orbyte
/// reads the result to suggest a template. No game is running here, so it's the best case.
fn speeds(g: &Gpu, say: &mut impl FnMut(bool, &str, String)) {
    let run = |w: u32, h: u32, kbps: u32, bframes: u32, codec: Codec| -> Result<(f64, f64, bool), String> {
        let seen = Arc::new(Mutex::new((0u32, 0u64, false, true)));
        let s2 = seen.clone();
        let set = Settings { w, h, fps: 60, kbps, hardware: true, direct: true, codec, key_secs: 2, bframes, effort: None };
        let e = Encoder::new(g, set, Box::new(move |dts, f| {
            let mut s = s2.lock().unwrap();
            s.3 &= s.0 == 0 || dts > s.1;
            (s.0, s.1, s.2) = (s.0 + 1, dts, s.2 | (f.cts > 34_000));
        }), logger()).map_err(|e| format!("{e:?}"))?;
        if e.name.starts_with("Processor") {
            return Err("no graphics card encoder".into());
        }
        let pic = g.target(w, h).map_err(|e| format!("{e:?}"))?;
        let (t0, mut busy) = (Instant::now(), 0.0);
        const N: u64 = 150;
        for i in 0..N {
            let us = i * 1_000_000 / 60;
            std::thread::sleep((t0 + Duration::from_micros(us)).saturating_duration_since(Instant::now()));
            let t = Instant::now();
            let quads: Vec<Quad> = (0..12).map(|k| bar(if k % 2 == 0 { "#2f7bff" } else { "#e8b931" }, ((i * 7 + k * 160) % 1920) as f32 / 1920.0, 0.04)).collect();
            g.scene(&pic, &quads, &HashMap::new());
            e.frame(g, &pic, us).map_err(|e| format!("{e:?}"))?;
            busy += t.elapsed().as_secs_f64() * 1000.0;
        }
        drop(e);
        let s = *seen.lock().unwrap();
        Ok((s.0 as f64 / N as f64, busy / N as f64, s.2 && s.3))
    };
    let mut good = serde_json::Map::new();
    for (name, w, h, kbps) in [("720", 1280, 720, 4500), ("936", 1664, 936, 6000), ("1080", 1920, 1080, 8000), ("1440", 2560, 1440, 24000), ("2160", 3840, 2160, 40000)] {
        match run(w, h, kbps, 0, Codec::H264) {
            Ok((part, ms, _)) => {
                good.insert(name.into(), serde_json::json!(part > 0.96));
                say(part > 0.96, &format!("{name}p at 60 fps"), format!("{:.0}% of frames, {} each", part * 100.0, took(ms)));
            }
            Err(e) => {
                good.insert(name.into(), serde_json::json!(false));
                say(false, &format!("{name}p at 60 fps"), e);
            }
        }
    }
    let b = matches!(run(1920, 1080, 6000, 2, Codec::H264), Ok((part, _, true)) if part > 0.96);
    say(true, "B-frames", if b { "supported, so motion can look sharper".into() } else { "not supported here, so they stay off".into() });
    for c in [Codec::Hevc, Codec::Av1] {
        if crate::encoder::can_make().contains(&c.name()) {
            let r = run(1920, 1080, 8000, 0, c);
            let ok = matches!(r, Ok((part, ..)) if part > 0.96);
            say(ok, &format!("{} at 1080p 60", c.name()), r.map_or_else(|e| e, |(p, ms, _)| format!("{:.0}% of frames, {} each", p * 100.0, took(ms))));
        } else {
            say(true, c.name(), "this graphics card doesn't make it, which is fine".into());
        }
    }
    say(true, "Virtual camera", match crate::camera::installed() { None => "not added", Some(true) => "added", Some(false) => "added, but from another version" }.into());
    let _ = std::fs::write(crate::app::folder().join("bench.json"), serde_json::json!({ "ok": good, "b": b }).to_string());
}

/// Opens a small see-through page and checks its colors and transparency.
fn page(g: &Gpu, say: &mut impl FnMut(bool, &str, String)) {
    let Ok(dev) = winrt_device(g) else { return };
    let web = crate::web::Web::start(logger());
    let html = "data:text/html,<style>body{margin:0;background:transparent}div{width:50vw;height:100vh;background:rgb(0,255,0)}</style><div></div>";
    web.send(crate::web::Msg::Pages(vec![orbyte_core::state::Page { id: "test".into(), kind: "browser".into(), url: html.into(), w: 200, h: 100, css: String::new(), opt: Default::default() }]));
    let (t, mut c, mut last) = (Instant::now(), ScreenCapture::new("web:test"), String::from("no picture arrived"));
    while t.elapsed() < Duration::from_secs(12) {
        std::thread::sleep(Duration::from_millis(100));
        let Some(p) = c.poll(g, &dev) else { continue };
        let pics = HashMap::from([("p".to_string(), p)]);
        let q = Quad { source: "p".into(), kind: "browser".into(), target: String::new(), hue: String::new(), rect: [0.0, 0.0, 1.0, 1.0], clip: [0.0, 0.0, 1.0, 1.0], look: Default::default(), mask: None };
        let go = || -> windows::core::Result<Vec<u8>> {
            let t = g.target(200, 100)?;
            g.scene(&t, &[bar("#ff0000", 0.0, 1.0), q.clone()], &pics);
            g.read(&t)
        };
        let Ok(px) = go() else { continue };
        let at = |x: usize| [px[(50 * 200 + x) * 4], px[(50 * 200 + x) * 4 + 1], px[(50 * 200 + x) * 4 + 2]];
        if at(40) == [0, 255, 0] && at(160) == [0, 0, 255] {
            web.send(crate::web::Msg::Quit);
            return say(true, "Web pages in scenes", "see-through parts work".into());
        }
        last = format!("wrong colors {:?} {:?}", at(40), at(160));
    }
    web.send(crate::web::Msg::Quit);
    say(false, "Web pages in scenes", last);
}

/// Plays back the newest test video.
fn replay(g: &Gpu, say: &mut impl FnMut(bool, &str, String)) {
    let newest = std::fs::read_dir(videos()).into_iter().flatten().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "mp4") && p.to_string_lossy().contains(" test ")).max_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok());
    let Some(p) = newest else { return say(false, "Replays", "there's no test video to play".into()) };
    let (mut v, mut n, t) = (crate::player::Player::new(&p, 2.0, false, false, g, logger()), 0, Instant::now());
    while t.elapsed() < Duration::from_secs(8) {
        match v.poll(g) {
            Ok(p) => n += p.is_some() as u32,
            Err(()) => break,
        }
        std::thread::sleep(Duration::from_millis(16));
    }
    say(n > 20, "Replays", if n > 20 { String::new() } else { "the test video didn't play back".into() });
}

fn screens(g: &Gpu, say: &mut impl FnMut(bool, &str, String)) {
    let Ok(dev) = winrt_device(g) else { return say(false, "Screen capture", "not supported on this Windows version".into()) };
    for m in capture::monitors() {
        let mut c = ScreenCapture::new(&m.id);
        let (t, mut got): (_, Option<Pic>) = (Instant::now(), None);
        while got.is_none() && t.elapsed() < Duration::from_secs(3) {
            got = c.poll(g, &dev);
            std::thread::sleep(Duration::from_millis(16));
        }
        match got {
            Some(p) => say(true, &m.name, format!("{} x {}", p.w, p.h)),
            None => say(false, &m.name, c.error.clone().unwrap_or("no picture arrived".into())),
        }
    }
}
