//! Times sound encoding, stream packing, clips and recording.
use orbyte_core::{aac::{Aac, Bank}, codec::{Codec, Config}, flv, mp4::Mp4, replay::Ring};
use std::{hint::black_box, time::Instant};
fn best(mut f: impl FnMut() -> f64) -> (f64, f64) { let mut v: Vec<f64> = (0..7).map(|_| f()).collect(); v.sort_by(f64::total_cmp); (v[0], v[3]) }
fn show(n: &str, v: (f64, f64)) { println!("{n:56} best {:9.2}  middle {:9.2} us", v.0, v.1) }
fn main() {
    let loud: Vec<Vec<f32>> = (0..32).map(|b| (0..1024).flat_map(|i| { let t = (b * 1024 + i) as f32; [(t * 0.031).sin() * 0.3 + (t * 0.41).sin() * 0.1 + ((t * 12.9898).sin() * 43758.5).fract() * 0.05; 2] }).collect()).collect();
    let quiet = vec![0f32; 2048];
    for (n, silent, k) in [("AAC 160k, one block of sound", false, 160), ("AAC 320k, one block of sound", false, 320), ("AAC 160k, one block of silence", true, 160)] {
        show(n, best(|| { let mut a = Aac::new(k).unwrap(); let t = Instant::now(); for i in 0..400 { black_box(a.push(if silent { &quiet } else { &loud[i % 32] })); } t.elapsed().as_secs_f64() * 1e6 / 400.0 }));
    }
    // Live, VOD and recording, then the same with four separate tracks of which three are silent.
    let other: Vec<Vec<f32>> = loud.iter().map(|b| b.iter().map(|s| s * 0.5).collect()).collect();
    for (n, tracks, same) in [("live, VOD and recording alike", false, true), ("the same, VOD without music", false, false), ("alike, plus four tracks, three silent", true, true)] {
        let mixes = |i: usize| { let l = &loud[i % 32][..]; let mut m = vec![("live", l), ("vod", if same { l } else { &other[i % 32][..] }), ("rec", l)]; if tracks { m.extend([("a", &other[i % 32][..]), ("b", &quiet[..]), ("c", &quiet[..]), ("d", &quiet[..])]); } m };
        show(&format!("{n}: one encoder each"), best(|| { let mut a: Vec<Aac> = mixes(0).iter().map(|_| Aac::new(160).unwrap()).collect(); let t = Instant::now(); for i in 0..400 { for (a, m) in a.iter_mut().zip(mixes(i)) { black_box(a.push(m.1)); } } t.elapsed().as_secs_f64() * 1e6 / 400.0 }));
        show(&format!("{n}: shared"), best(|| { let mut b = Bank::new(160); let t = Instant::now(); for i in 0..400 { black_box(b.push(i as u64 * 21333, 0, &mixes(i))); } t.elapsed().as_secs_f64() * 1e6 / 400.0 }));
    }
    let pic = vec![7u8; 12_500];
    show("wrap one picture for streaming", best(|| { let t = Instant::now(); for _ in 0..5000 { black_box(flv::video_frame(Codec::H264, black_box(&pic), false, 0)); } t.elapsed().as_secs_f64() * 1e6 / 5000.0 }));
    let cfg = Config { codec: Codec::H264, data: vec![1; 40].into(), ..Default::default() };
    let data = flv::video_frame(Codec::H264, &pic, false, 0);
    let fill = |r: &mut Ring, n: u64| for i in 0..n { r.video(i * 16667, 0, i % 120 == 0, data.clone(), (i % 120 == 0).then_some(&cfg)); if i % 4 != 0 { r.sound(i * 16667, data.slice(..400)); } };
    show("clip buffer, one picture and sound", best(|| { let mut r = Ring::new(50); fill(&mut r, 3600); let t = Instant::now(); for i in 3600..13600u64 { r.video(i * 16667, 0, i % 120 == 0, data.clone(), None); r.sound(i * 16667, data.slice(..400)); } t.elapsed().as_secs_f64() * 1e6 / 10000.0 }));
    let mut r = Ring::new(50); fill(&mut r, 3300);
    show("save a 45 second clip", best(|| { let t = Instant::now(); let mut v = Vec::new(); r.save(&mut v, (1920, 1080), &[0x11, 0x90], 45).unwrap(); black_box(v.len()); t.elapsed().as_secs_f64() * 1e6 }));
    show("copy the clip buffer (holds up the engine)", best(|| { let t = Instant::now(); black_box(r.clone()); t.elapsed().as_secs_f64() * 1e6 }));
    show("record one second to a file", best(|| { let mut m = Mp4::new(std::io::sink(), 1920, 1080, vec![0x11, 0x90]); let t = Instant::now(); for i in 0..1200u64 { m.video(i * 16667, 0, i % 60 == 0, data.clone(), Some(&cfg)).unwrap(); m.audio(i * 800, data.slice(..400)); } t.elapsed().as_secs_f64() * 1e6 / 20.0 }));
}
