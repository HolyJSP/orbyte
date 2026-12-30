//! Plays messages to the stand-in and prints what it does, for `tests/standin.py`.
use orbyte_core::standin::StandIn;
use serde_json::{Value, json};
use std::io::BufRead;

fn main() {
    let mut lines = std::io::stdin().lock().lines().map(|l| serde_json::from_str::<Value>(&l.unwrap()).unwrap());
    let first = lines.next().unwrap();
    let mut s = StandIn::new(&first["set"], first["kept"].clone(), &first["emotes"]);
    for m in lines {
        let now = m["now"].as_u64().unwrap();
        let d = if m["tick"] == true { s.tick(now) } else { s.hear(&m["m"], now) };
        println!("{}", json!({ "out": d.out, "wake": d.wake }));
    }
    let (k, d) = s.finish();
    println!("{}", json!({ "kept": k, "out": d.out }));
}
