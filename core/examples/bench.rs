//! Times the busiest parts of the engine: `cargo run --release -p orbyte-core --example bench`.
//! It only uses public functions, so the same file can time an older version.
use orbyte_core::codec::{Codec, Parser};
use orbyte_core::mixer::{Feed, Mixer};
use orbyte_core::state::{Plan, State, is_page, merge};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::hint::black_box;
use std::time::Instant;

/// Best of several runs: the least disturbed by everything else on the PC.
fn best(runs: u32, mut f: impl FnMut() -> f64) -> f64 {
    (0..runs).map(|_| f()).fold(f64::MAX, f64::min)
}
fn noise(seed: &mut u64) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed as f64 / u64::MAX as f64) as f32 * 2.0 - 1.0
}

/// Microseconds to mix one block (21.3 ms of sound).
fn audio(fx: &str, stereo_mic: bool, quiet: bool) -> f64 {
    let ch = format!(
        r#"[{{"id":"mic","v":82,"mic":1,"r":{{"live":1,"vod":1,"rec":1}},"fx":{fx}}},
        {{"id":"game","v":70,"r":{{"live":1,"vod":1,"rec":1}},"fx":[]}},
        {{"id":"music","v":60,"r":{{"live":1,"vod":0,"rec":1}},"fx":[{{"k":"duck","on":true,"v":[12]}}]}},
        {{"id":"chat","v":75,"r":{{"live":1,"vod":1,"rec":1}},"fx":[{{"k":"limit","on":true,"v":[-1]}}]}},
        {{"id":"alerts","v":80,"r":{{"live":1,"vod":1,"rec":1}},"fx":[]}}]"#
    );
    let ch: Vec<orbyte_core::state::Channel> = serde_json::from_str(&ch).unwrap();
    let mut s = 88172645463325252u64;
    const N: usize = 1024;
    let blocks = 400;
    let pcm: Vec<Vec<f32>> = (0..16)
        .map(|b| (0..N).flat_map(|i| {
            if quiet { return [0.0; 2] }
            let v = ((b * N + i) as f32 * 0.03).sin() * 0.3 + noise(&mut s) * 0.05;
            [v, if stereo_mic { v * 0.8 + noise(&mut s) * 0.01 } else { v }]
        }).collect())
        .collect();
    best(5, || {
        let mut feeds: HashMap<String, Feed> = ch.iter().map(|c| (c.id.clone(), Feed::default())).collect();
        let mut m = Mixer::default();
        let t = Instant::now();
        for i in 0..blocks {
            for f in feeds.values_mut() {
                f.push(&pcm[i % 16]);
            }
            black_box(m.mix(&ch, N, false, |id, b| feeds.get_mut(id).unwrap().pull(b)));
        }
        t.elapsed().as_secs_f64() * 1e6 / blocks as f64
    })
}

/// Microseconds to split and repack one encoded picture.
fn packets(bytes: usize) -> f64 {
    let mut s = 1234567u64;
    let mut d = vec![0, 0, 0, 1, 9, 0x10, 0, 0, 0, 1, 0x41];
    // Encoded video never holds a start code, so neither does this.
    d.extend((0..bytes).map(|_| ((noise(&mut s) * 127.0) as i32 & 0xff) as u8).map(|b| if b < 2 { 3 } else { b }));
    let mut p = Parser::new(Codec::H264);
    best(5, || {
        let t = Instant::now();
        for _ in 0..400 {
            black_box(p.frame(black_box(&d)));
        }
        t.elapsed().as_secs_f64() * 1e6 / 400.0
    })
}

/// A busy setup: eight scenes, each with a camera scene inside.
pub fn busy() -> State {
    let src = |s: usize| (0..12).map(|i| format!(r##"{{"id":"s{s}-{i}","type":"{}","target":"{}","ref":"cam","hue":"#112233","l":[{},10,40,40],"v":[5,{},60,20],"on":true}}"##, ["bg", "screen", "image", "text", "browser", "alert", "chat", "scene", "video", "image", "text", "cam"][i], if i == 1 { "win:cs2.exe|SDL_app|Counter-Strike 2" } else if i == 11 { "cam:usb" } else { "" }, i * 4, i * 6)).collect::<Vec<_>>().join(",");
    let scenes = (0..8).map(|s| format!(r#"{{"id":"scene{s}","src":[{}]}}"#, src(s))).collect::<Vec<_>>().join(",");
    serde_json::from_str(&format!(r##"{{"scene":"scene0","scenes":[{scenes},{{"id":"cam","src":[{{"id":"c1","type":"cam","target":"cam:usb","l":[0,0,100,100],"v":[0,0,100,100],"on":true}},{{"id":"c2","type":"bg","hue":"#ffffff","l":[0,90,100,10],"v":[0,90,100,10],"on":true}}]}}],"ch":[]}}"##)).unwrap()
}

fn main() {
    let voice = r#"[{"k":"noise","on":true,"v":[60]},{"k":"gate","on":true,"v":[-38,-44]},{"k":"comp","on":true,"v":[-18,4]},{"k":"limit","on":true,"v":[-1]}]"#;
    println!("mix, no effects           {:8.1} us/block", audio("[]", false, false));
    println!("mix, Clear voice, mono mic{:8.1} us/block", audio(voice, false, false));
    println!("mix, Clear voice, stereo  {:8.1} us/block", audio(voice, true, false));
    println!("mix, Clear voice, silence {:8.1} us/block", audio(voice, false, true));
    println!("packet 12 KB (6 Mbps)     {:8.2} us", packets(12_500));
    println!("packet 100 KB (keyframe)  {:8.2} us", packets(100_000));
    let st = busy();
    println!("one scene layout          {:8.2} us", best(5, || {
        let t = Instant::now();
        for _ in 0..5000 {
            black_box(st.quads(black_box("scene0"), false));
        }
        t.elapsed().as_secs_f64() * 1e6 / 5000.0
    }));
    // One round of the drawing thread, up to 240 a second: before 0.20 it worked all this out every time.
    let again = |st: &State| {
        let mut on = HashSet::new();
        for v in [false, true] {
            on.extend(st.quads("scene0", v).into_iter().filter(|q| !q.target.is_empty()).map(|q| q.target));
        }
        let pages: HashSet<String> = st.quads("scene0", false).into_iter().chain(st.quads("scene0", true)).filter(|q| is_page(&q.kind)).map(|q| q.source).collect();
        let vids: HashSet<String> = st.quads("scene0", false).into_iter().chain(st.quads("scene0", true)).filter(|q| q.kind == "video").map(|q| q.source).collect();
        black_box((on, pages, vids.iter().map(|v| st.video(v)).collect::<Vec<_>>(), st.quads("scene0", false)));
    };
    let time = |f: &mut dyn FnMut()| best(5, || {
        let t = Instant::now();
        (0..2000).for_each(|_| f());
        t.elapsed().as_secs_f64() * 1e6 / 2000.0
    });
    println!("round, worked out again   {:8.2} us", time(&mut || again(&st)));
    let plan = Plan::new(&st, &["scene0"]);
    println!("round, kept               {:8.2} us", time(&mut || { black_box((plan.is_for(black_box(&["scene0"])), plan.quads("scene0", false))); }));
    // One step of a volume fader.
    let src: Vec<Value> = (0..12).map(|i| json!({ "id": format!("x{i}"), "name": format!("Source {i}"), "type": "image", "l": [1, 2, 40, 40], "v": [1, 2, 40, 40], "on": true, "hue": "#112233", "opt": {}, "look": {} })).collect();
    let ch: Vec<Value> = (0..5).map(|i| json!({ "id": format!("c{i}"), "name": "Sound", "v": 50, "mute": false, "r": { "live": 1, "vod": 1, "rec": 1 }, "fx": [] })).collect();
    let whole = json!({ "t": "state", "s": { "scene": "s0", "scenes": (0..10).map(|i| json!({ "id": format!("s{i}"), "name": "Scene", "src": src })).collect::<Vec<_>>(), "ch": ch, "acts": (0..80).map(|i| json!({ "id": i, "who": "someone", "kind": "follow", "site": "twitch", "at": 1790000000000u64 })).collect::<Vec<_>>() }, "docks": {}, "air": null });
    let part = json!({ "t": "state", "part": true, "s": { "ch": ch }, "docks": {} });
    let (long, short) = (whole.to_string(), part.to_string());
    println!("fader step, everything    {:8.2} us  ({} bytes)", time(&mut || {
        let v: Value = serde_json::from_str(&long).unwrap();
        let raw = v["s"].clone();
        let s = State::deserialize(raw).unwrap();
        black_box((s.pages(), json!({ "S": v["s"], "docks": v["docks"] })));
    }), long.len());
    let (mut all, mut air) = (Value::Null, Value::Null);
    let was = merge(&mut all, &mut air, &whole).unwrap();
    println!("fader step, what changed  {:8.2} us  ({} bytes)", time(&mut || {
        let v: Value = serde_json::from_str(&short).unwrap();
        let s = merge(&mut all, &mut air, &v).unwrap();
        black_box(was.same_but_sound(&s));
    }), short.len());
}
