//! Budgets for the parts that run all through a stream. A change that makes one of them slower or hungrier fails here.
//! Memory requests are counted exactly. Times are the slow end (99 of 100 are faster), only in release builds, with
//! enough room that a busy PC doesn't trip them: `cargo test --release -p orbyte-core --test budget`.
use orbyte_core::codec::{Codec, Parser};
use orbyte_core::lean::buried;
use orbyte_core::mixer::{Feed, Mixer};
use orbyte_core::state::{Channel, Plan, State};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::HashMap;
use std::time::Instant;

struct Counting;
thread_local!(static ASKED: Cell<u64> = const { Cell::new(0) });
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = ASKED.try_with(|a| a.set(a.get() + 1));
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static ALL: Counting = Counting;

/// Memory requests for each run once it's settled, and the 99th of 100 times in microseconds.
fn cost(name: &str, runs: usize, mut f: impl FnMut(usize)) -> (f64, f64) {
    (0..runs / 4).for_each(&mut f);
    let was = ASKED.get();
    let mut t = Vec::with_capacity(runs);
    let own = ASKED.get() - was;
    for i in 0..runs {
        let at = Instant::now();
        f(i);
        t.push(at.elapsed().as_secs_f64() * 1e6);
    }
    let asked = (ASKED.get() - was - own) as f64 / runs as f64;
    t.sort_by(f64::total_cmp);
    println!("{name:<24} {asked:6.2} requests  usual {:7.1} us  p99 {:7.1} us  worst {:7.1} us", t[runs / 2], t[runs * 99 / 100], t[runs - 1]);
    (asked, if cfg!(debug_assertions) { 0.0 } else { t[runs * 99 / 100] })
}

#[test]
fn sound() {
    let ch: Vec<Channel> = serde_json::from_str(r#"[
        {"id":"mic","v":82,"mic":1,"r":{"live":1,"vod":1,"rec":1},"fx":[{"k":"noise","on":true,"v":[]},{"k":"gate","on":true,"v":[-38,-44]},{"k":"comp","on":true,"v":[-18,4]},{"k":"eq","on":true,"v":[2,0,2]}]},
        {"id":"game","v":70,"r":{"live":1,"vod":1,"rec":1},"fx":[]},
        {"id":"music","v":60,"r":{"live":1,"vod":0,"rec":1},"fx":[{"k":"duck","on":true,"v":[12]}]},
        {"id":"chat","v":75,"r":{"live":1,"vod":1,"rec":1},"fx":[]}]"#).unwrap();
    let mut feeds: HashMap<String, Feed> = ch.iter().map(|c| (c.id.clone(), Feed::default())).collect();
    let pcm: Vec<f32> = (0..2048).map(|i| (i as f32 * 0.03).sin() * 0.3).collect();
    let mut m = Mixer::default();
    let (asked, p99) = cost("sound, 4 channels", 2000, |_| {
        feeds.values_mut().for_each(|f| f.push(&pcm));
        std::hint::black_box(m.mix(&ch, 1024, false, |id, b| feeds.get_mut(id).unwrap().pull(b)));
    });
    // One block is 21.3 ms of sound.
    assert!(asked <= SOUND, "{asked} memory requests a block");
    assert!(p99 < 5000.0, "{p99} us");
}
const SOUND: f64 = 24.0;

#[test]
fn picture_plan() {
    let src: Vec<String> = (0..12).map(|i| format!(r##"{{"id":"s{i}","type":"image","target":"","l":[{i},{i},50,50],"v":[0,0,100,30],"on":true}}"##)).collect();
    let st: State = serde_json::from_str(&format!(r##"{{"scene":"a","scenes":[{{"id":"a","name":"A","src":[{}]}}]}}"##, src.join(","))).unwrap();
    let (_, p99) = cost("plan a scene", 4000, |_| {
        std::hint::black_box(Plan::new(&st, &["a"]));
    });
    assert!(p99 < 500.0, "{p99} us");
    let plan = Plan::new(&st, &["a"]);
    let (asked, p99) = cost("what's covered", 20_000, |_| {
        std::hint::black_box(buried(plan.quads("a", false), |_| true));
    });
    // For every picture, so 60 times a second.
    assert!(asked <= 3.0, "{asked} memory requests a picture");
    assert!(p99 < 50.0, "{p99} us");
}

#[test]
fn packets() {
    let mut d = vec![0, 0, 0, 1, 0x41];
    d.extend((0..12_500u32).map(|i| (i * 31 % 251 + 4) as u8)); // 6 Mbps at 60 fps
    let mut p = Parser::new(Codec::H264);
    let (asked, p99) = cost("pack a picture", 10_000, |_| {
        std::hint::black_box(p.frame(&d));
    });
    assert!(asked <= 6.0, "{asked} memory requests a picture");
    assert!(p99 < 300.0, "{p99} us");
}
