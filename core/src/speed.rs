//! Upload speed test: sends junk for a few seconds and counts what arrived.
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

/// Cloudflare's public speed test.
pub const URL: &str = "https://speed.cloudflare.com/__up";

/// Upload in Mbps.
pub async fn upload(http: &reqwest::Client, url: &str, secs: f64) -> Result<f64, String> {
    let (sent, stop) = (Arc::new(AtomicU64::new(0)), Arc::new(AtomicBool::new(false)));
    let mut jobs = Vec::new();
    for _ in 0..4 {
        let (http, url, sent, stop) = (http.clone(), url.to_string(), sent.clone(), stop.clone());
        jobs.push(tokio::spawn(async move {
            let mut size = 64 << 10;
            while !stop.load(Relaxed) {
                let t = Instant::now();
                let r = http.post(&url).header("Content-Type", "application/octet-stream").body(vec![b'0'; size]).timeout(Duration::from_secs(20)).send().await;
                if !r.is_ok_and(|r| r.status().is_success()) {
                    return false;
                }
                sent.fetch_add(size as u64, Relaxed);
                if t.elapsed() < Duration::from_millis(400) {
                    size = (size * 2).min(4 << 20);
                }
            }
            true
        }));
    }
    tokio::time::sleep(Duration::from_millis(1500)).await; // connections warm up
    let (from, t) = (sent.load(Relaxed), Instant::now());
    tokio::time::sleep(Duration::from_secs_f64(secs)).await;
    let mbps = (sent.load(Relaxed) - from) as f64 * 8.0 / 1e6 / t.elapsed().as_secs_f64();
    stop.store(true, Relaxed);
    jobs.iter().for_each(|j| j.abort());
    if mbps < 0.05 { Err("The speed test couldn't connect. Check your internet and try again.".into()) } else { Ok(mbps) }
}
