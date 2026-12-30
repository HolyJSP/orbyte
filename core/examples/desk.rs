//! The clip editor in an ordinary browser, for testing without Windows:
//! `cargo run -p orbyte-core --example desk -- <port> <folder with clips> <ui folder>`.
use orbyte_core::clip::Desk;
use std::io::{BufRead, BufReader, Read, Write};
use std::sync::{Arc, Mutex};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let desk = Arc::new(Mutex::new(Desk::new(a[2].clone().into())));
    for s in std::net::TcpListener::bind(format!("127.0.0.1:{}", a[1])).unwrap().incoming().flatten() {
        let (desk, ui) = (desk.clone(), a[3].clone());
        std::thread::spawn(move || {
            let mut r = BufReader::new(s.try_clone().unwrap());
            let mut w = s;
            loop {
                let (mut first, mut range, mut len) = (String::new(), None, 0);
                if r.read_line(&mut first).unwrap_or(0) == 0 { return }
                loop {
                    let mut l = String::new();
                    if r.read_line(&mut l).unwrap_or(0) < 3 { break }
                    let (k, v) = l.trim().split_once(':').unwrap_or_default();
                    match k.to_lowercase().as_str() { "range" => range = Some(v.trim().to_string()), "content-length" => len = v.trim().parse().unwrap_or(0), _ => {} }
                }
                let mut body = vec![0; len];
                if r.read_exact(&mut body).is_err() { return }
                let path = first.split(' ').nth(1).unwrap_or("/").trim_start_matches('/');
                let (code, kind, at, b) = if let Some(p) = path.strip_prefix("api/") {
                    let x = desk.lock().unwrap().ask(p, range.as_deref(), &body);
                    (x.code, x.kind, x.range, x.body)
                } else {
                    let p = if path.is_empty() { "editor.html" } else { path };
                    let kind = match p.rsplit('.').next() { Some("js") => "text/javascript", Some("css") => "text/css", Some("svg") => "image/svg+xml", Some("html") => "text/html", _ => "application/octet-stream" };
                    std::fs::read(format!("{ui}/{p}")).map_or((404, "text/plain", None, vec![]), |b| (200, kind, None, b))
                };
                let at = at.map_or(String::new(), |(a, b, n)| format!("Content-Range: bytes {a}-{b}/{n}\r\nAccept-Ranges: bytes\r\n"));
                if write!(w, "HTTP/1.1 {code} X\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n{at}Cache-Control: no-store\r\n\r\n", b.len()).and_then(|_| w.write_all(&b)).is_err() { return }
            }
        });
    }
}
