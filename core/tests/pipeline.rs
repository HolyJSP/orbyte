//! End to end with real H.264 from ffmpeg: record to MP4 and stream over RTMP, then let ffprobe
//! judge the results. Skipped when ffmpeg isn't installed.
use orbyte_core::codec::{Codec, Config, Frame, Parser};
use orbyte_core::{aac::Aac, config::Destination, flv, h264, live::Live, media::Kind, mp4::Mp4};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const FPS: u64 = 30;

fn have() -> bool {
    Command::new("ffmpeg").arg("-version").output().is_ok()
}
/// Encoded test-pattern frames, one access unit each.
fn frames(secs: u64) -> Vec<Frame> {
    let out = Command::new("ffmpeg")
        .args(["-v", "error", "-f", "lavfi", "-i", &format!("testsrc2=s=640x360:r={FPS}:d={secs}"), "-c:v", "libx264", "-preset", "ultrafast", "-tune", "zerolatency", "-x264-params", "aud=1:slices=1:sliced-threads=0", "-g", "30", "-pix_fmt", "yuv420p", "-f", "h264", "-"])
        .output()
        .unwrap()
        .stdout;
    let mut units: Vec<Vec<u8>> = vec![];
    for n in h264::nals(&out) {
        if n[0] & 0x1f == 9 {
            units.push(vec![]);
        }
        let u = units.last_mut().unwrap();
        u.extend([0, 0, 0, 1]);
        u.extend(n);
    }
    let mut p = Parser::new(Codec::H264);
    units.iter().map(|u| p.frame(u)).collect()
}
fn tone(from: u64, n: usize) -> Vec<f32> {
    (0..n).flat_map(|i| [((from + i as u64) as f32 * 0.0576).sin() * 0.3; 2]).collect()
}
fn probe(file: &str) -> String {
    let o = Command::new("ffprobe").args(["-v", "error", "-count_frames", "-show_entries", "stream=codec_name,width,height,nb_read_frames,duration,sample_rate,channels", "-of", "compact", file]).output().unwrap();
    assert!(o.stderr.is_empty(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8(o.stdout).unwrap()
}
fn field(s: &str, line: &str, k: &str) -> f64 {
    let l = s.lines().find(|l| l.contains(line)).unwrap_or_else(|| panic!("no {line} in {s}"));
    l.split('|').find_map(|p| p.strip_prefix(&format!("{k}="))).unwrap().trim().parse().unwrap()
}

#[test]
fn records_a_clean_mp4() {
    if !have() {
        return;
    }
    let f = frames(5);
    assert_eq!(f.len(), 150);
    let mut aac = Aac::new(160).unwrap();
    let path = std::env::temp_dir().join("orbyte-test.mp4");
    let mut m = Mp4::new(std::fs::File::create(&path).unwrap(), 640, 360, aac.asc.clone());
    let (mut pos, mut made) = (0u64, 0u64);
    for (i, fr) in f.iter().enumerate() {
        m.video(i as u64 * 1_000_000 / FPS, 0, fr.key, fr.data.clone().into(), fr.config.as_ref()).unwrap();
        for a in aac.push(&tone(pos, 1600)) {
            m.audio(made * 1024, a.into());
            made += 1;
        }
        pos += 1600;
    }
    m.finish().unwrap();
    let p = path.to_str().unwrap();
    let s = probe(p);
    assert_eq!(field(&s, "h264", "nb_read_frames"), 150.0, "{s}");
    assert_eq!(field(&s, "h264", "width"), 640.0);
    assert_eq!(field(&s, "aac", "sample_rate"), 48000.0);
    assert!((field(&s, "aac", "nb_read_frames") - 234.0).abs() <= 3.0, "{s}");
    let d = Command::new("ffmpeg").args(["-v", "warning", "-xerror", "-i", p, "-f", "null", "-"]).output().unwrap();
    assert!(d.status.success() && d.stderr.is_empty(), "{}", String::from_utf8_lossy(&d.stderr));
    // cut off mid-file, as after a crash: everything before the cut still plays
    let all = std::fs::read(&path).unwrap();
    let cut = std::env::temp_dir().join("orbyte-cut.mp4");
    std::fs::write(&cut, &all[..all.len() * 7 / 10]).unwrap();
    let o = Command::new("ffprobe").args(["-v", "quiet", "-count_frames", "-select_streams", "v", "-show_entries", "stream=nb_read_frames", "-of", "csv=p=0", cut.to_str().unwrap()]).output().unwrap();
    assert!(String::from_utf8_lossy(&o.stdout).trim().parse::<u32>().unwrap() > 60);
}

#[tokio::test(flavor = "multi_thread")]
async fn streams_with_a_rewind_and_no_reconnect() {
    if !have() {
        return;
    }
    let got = std::env::temp_dir().join("orbyte-live.flv");
    let port = 19377;
    let mut server = Command::new("ffmpeg")
        .args(["-y", "-v", "error", "-listen", "1", "-i", &format!("rtmp://127.0.0.1:{port}/live/key"), "-c", "copy", got.to_str().unwrap()])
        .stdin(Stdio::null())
        .spawn()
        .unwrap();
    tokio::time::sleep(Duration::from_millis(800)).await;
    let f = frames(8);
    let live = Live::start(
        &tokio::runtime::Handle::current(),
        vec![Destination { name: "Test".into(), url: format!("rtmp://127.0.0.1:{port}/live"), key: "key".into(), enabled: true, vod: false, modern: true }],
        std::sync::Arc::new(|m| println!("{m}")),
    );
    let mut aac = Aac::new(160).unwrap();
    live.packet(Kind::Data, 0, flv::metadata(Codec::H264, 640, 360, 30, 2000, 160));
    live.packet(Kind::Video, 0, flv::video_header(f[0].config.as_ref().unwrap()));
    live.packet(Kind::Audio, 0, flv::aac_header(&aac.asc));
    let (t0, mut pos, mut made) = (Instant::now(), 0u64, 0u64);
    for (i, fr) in f.iter().enumerate() {
        let ts = i as u64 * 1000 / FPS;
        tokio::time::sleep_until((t0 + Duration::from_millis(ts)).into()).await;
        live.packet(Kind::Video, ts as u32, flv::video_frame(Codec::H264, &fr.data, fr.key, 0));
        for a in aac.push(&tone(pos, 1600)) {
            live.packet(Kind::Audio, (made * 1024 / 48) as u32, flv::aac_frame(&a));
            made += 1;
        }
        pos += 1600;
        if i == 150 {
            let (e, o) = live.status().await;
            assert_eq!(o[0].state, "live", "{o:?} {e:?}");
            live.set_delay(3, "Rewind");
        }
    }
    live.end();
    let wait = Instant::now();
    while !live.done() && wait.elapsed() < Duration::from_secs(10) {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(live.done());
    let waited = wait.elapsed().as_secs_f32();
    assert!((2.0..5.5).contains(&waited), "delayed viewers get the last seconds: {waited}");
    server.wait().unwrap();
    let s = probe(got.to_str().unwrap());
    let n = field(&s, "h264", "nb_read_frames");
    assert!((315.0..=370.0).contains(&n), "8 s plus the 3 s replay: {n} {s}");
    assert_eq!(live.lost(), 0);
}

/// A real message from the interface, so the two sides can't drift apart unnoticed.
#[test]
fn understands_the_interface() {
    let s: orbyte_core::state::State = serde_json::from_str(include_str!("data/interface-state.json")).unwrap();
    let q = s.quads("game", false);
    assert_eq!(q.iter().map(|q| q.kind.as_str()).collect::<Vec<_>>(), ["window", "cam", "text"]);
    assert!(q[0].target.starts_with("win:cs2.exe|") && q[0].rect == [0.0, 0.0, 1.0, 1.0]);
    assert_eq!(s.ch.iter().map(|c| c.target.as_str()).collect::<Vec<_>>(), ["in:default", "out:default", "app:spotify.exe"]);
    assert!(s.ch[0].mic && s.ch.iter().all(|c| c.r.live && c.r.rec) && s.ch[0].fx[0].k == "noise");
    assert!(s.out.l.on && !s.out.v.on && s.enc == "gpu" && s.out.l.size() == (1920, 1080));
}

#[test]
fn understands_first_launch_setup() {
    let s: orbyte_core::state::State = serde_json::from_str(include_str!("data/first-launch-state.json")).unwrap();
    assert_eq!((s.trans_ms, s.sting.cut, s.trans.as_str()), (400.0, 50.0, "fade"));
    assert_eq!(s.quads("game", true)[0].rect, [0.0, 0.3, 1.0, 0.7]);
    assert_eq!(s.out.l.kbps(), 6000);
}

#[test]
fn saves_a_clip_from_the_last_seconds() {
    if !have() {
        return;
    }
    let f = frames(12);
    let mut aac = Aac::new(160).unwrap();
    let (mut ring, mut made) = (orbyte_core::replay::Ring::default(), 0u64);
    assert!(ring.save(vec![], (640, 360), &aac.asc, 5).is_err());
    let t0 = 90_000_000; // the app has been open for a while
    for (i, fr) in f.iter().enumerate() {
        ring.video(t0 + i as u64 * 1_000_000 / FPS, 0, fr.key, fr.data.clone().into(), fr.config.as_ref());
        for a in aac.push(&tone(i as u64 * 1600, 1600)) {
            ring.sound(t0 + made * 1024 * 1000 / 48, a.into());
            made += 1;
        }
    }
    let path = std::env::temp_dir().join("orbyte-clip.mp4");
    let secs = ring.save(std::fs::File::create(&path).unwrap(), (640, 360), &aac.asc, 5).unwrap();
    assert!((5.0..=6.1).contains(&secs), "{secs}");
    let s = probe(path.to_str().unwrap());
    let (v, a) = (field(&s, "h264", "nb_read_frames"), field(&s, "aac", "nb_read_frames"));
    assert!((150.0..=185.0).contains(&v) && (a / 46.875 - v / 30.0).abs() < 0.2, "{s}");
    let d = Command::new("ffmpeg").args(["-v", "warning", "-xerror", "-i", path.to_str().unwrap(), "-f", "null", "-"]).output().unwrap();
    assert!(d.status.success() && d.stderr.is_empty(), "{}", String::from_utf8_lossy(&d.stderr));
}

fn key_frame() -> bytes::Bytes {
    flv::video_frame(Codec::H264, &[0, 0, 0, 2, 0x65, 1], true, 0)
}

/// Twitch gets the second sound track, other sites don't, and gaps are silent rather than leaking.
#[tokio::test(flavor = "multi_thread")]
async fn sends_the_vod_sound_to_twitch_only() {
    use orbyte_core::{engine::EngineMsg, rtmp::server};
    let (mut got, mut to) = (vec![], vec![]);
    for vod in [true, false] {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        to.push(Destination { name: "T".into(), url: format!("rtmp://{}/app", l.local_addr().unwrap()), key: "k".into(), enabled: true, vod, modern: true });
        let (tx, rx) = tokio::sync::mpsc::channel(4096);
        got.push(rx);
        tokio::spawn(server::serve(l, server::IngestCtx { stream_key: std::sync::Arc::new(std::sync::Mutex::new("k".into())), active: Default::default(), tx, log: std::sync::Arc::new(|_| {}) }));
    }
    let live = Live::start(&tokio::runtime::Handle::current(), to, std::sync::Arc::new(|m| println!("{m}")));
    live.packet(Kind::Video, 0, flv::video_header(&Config { codec: Codec::H264, data: vec![1, 100, 0, 31] }));
    live.packet(Kind::Audio, 0, flv::aac_header(&[0x11, 0x90]));
    for i in 0..30u32 {
        if i % 10 == 0 {
            live.packet(Kind::Video, i * 21, key_frame());
        }
        live.sound(i * 21, flv::aac_frame(b"music"), (i != 20).then(|| b"clean".to_vec().into()));
        tokio::time::sleep(Duration::from_millis(21)).await;
    }
    tokio::time::sleep(Duration::from_millis(400)).await;
    for (rx, vod) in got.iter_mut().zip([true, false]) {
        let mut all = vec![];
        while let Ok(m) = rx.try_recv() {
            if let EngineMsg::Packet(p) = m {
                all.push(p.data);
            }
        }
        let count = |w: &[u8]| all.iter().filter(|d| d.starts_with(w)).count();
        let sent = count(b"\xaf\x01music");
        assert!(sent >= 29);
        let (head, clean) = (count(b"\x95\x00mp4a\x01\x11\x90"), count(b"\x95\x01mp4a\x01clean"));
        assert_eq!((head, count(b"\x95\x01mp4a\x01")), if vod { (1, sent) } else { (0, 0) });
        assert_eq!(clean, if vod { sent - 1 } else { 0 });
    }
}

/// A site that stops reading makes `behind_ms` grow, which is what lowers the bitrate.
#[tokio::test(flavor = "multi_thread")]
async fn notices_a_slow_upload() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let (front, back) = (tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap(), tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap());
    let (url, inner) = (format!("rtmp://{}/app", front.local_addr().unwrap()), back.local_addr().unwrap());
    let (tx, mut rx) = tokio::sync::mpsc::channel(4096);
    tokio::spawn(orbyte_core::rtmp::server::serve(back, orbyte_core::rtmp::server::IngestCtx { stream_key: std::sync::Arc::new(std::sync::Mutex::new("k".into())), active: Default::default(), tx, log: std::sync::Arc::new(|_| {}) }));
    tokio::spawn(async move { while rx.recv().await.is_some() {} });
    // a link that passes about 2 Mbps upward
    tokio::spawn(async move {
        let (mut ar, mut aw) = front.accept().await.unwrap().0.into_split();
        let (mut br, mut bw) = tokio::net::TcpStream::connect(inner).await.unwrap().into_split();
        tokio::spawn(async move { tokio::io::copy(&mut br, &mut aw).await });
        let mut b = vec![0; 12_500];
        while let Ok(n) = ar.read(&mut b).await {
            if n == 0 || bw.write_all(&b[..n]).await.is_err() { return }
            tokio::time::sleep(Duration::from_millis(n as u64 / 250)).await;
        }
    });
    let live = Live::start(&tokio::runtime::Handle::current(), vec![Destination { name: "Slow".into(), url, key: "k".into(), enabled: true, vod: false, modern: true }], std::sync::Arc::new(|_| {}));
    live.packet(Kind::Video, 0, flv::video_header(&Config { codec: Codec::H264, data: vec![1, 100, 0, 31] }));
    live.packet(Kind::Audio, 0, flv::aac_header(&[0x11, 0x90]));
    let big = vec![7u8; 100_000]; // 16 Mbps
    let mut worst = 0;
    for i in 0..160u32 {
        live.packet(Kind::Video, i * 50, flv::video_frame(Codec::H264, &big, i % 20 == 0, 0));
        tokio::time::sleep(Duration::from_millis(50)).await;
        if i == 10 {
            assert!(live.status().await.1[0].behind_ms < 1500);
        }
        worst = worst.max(live.status().await.1[0].behind_ms);
    }
    assert!(worst > 1500, "{worst}");
}

#[tokio::test(flavor = "multi_thread")]
async fn measures_upload_speed() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", l.local_addr().unwrap());
    tokio::spawn(async move {
        loop {
            let (mut c, _) = l.accept().await.unwrap();
            tokio::spawn(async move {
                // each of the four connections passes about 10 Mbps
                let (mut b, mut head, mut left) = (vec![0; 65536], String::new(), 0usize);
                while let Ok(n) = c.read(&mut b).await {
                    if n == 0 { return }
                    let mut body = n;
                    if left == 0 {
                        head += &String::from_utf8_lossy(&b[..n]);
                        let Some(e) = head.find("\r\n\r\n") else { continue };
                        left = head.to_lowercase().split("content-length: ").nth(1).unwrap().split('\r').next().unwrap().parse().unwrap();
                        body = head.len() - e - 4;
                        head.clear();
                    }
                    left -= body;
                    tokio::time::sleep(Duration::from_micros(body as u64 * 8 / 10)).await;
                    if left == 0 {
                        c.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n").await.unwrap();
                    }
                }
            });
        }
    });
    let mbps = orbyte_core::speed::upload(&reqwest::Client::new(), &url, 4.0).await.unwrap();
    assert!((15.0..60.0).contains(&mbps), "{mbps}");
    assert!(orbyte_core::speed::upload(&reqwest::Client::new(), "http://127.0.0.1:1/", 0.5).await.is_err());
}

/// Alerts, chat, a web page and a Lottie, as the interface really sends them.
#[test]
fn understands_page_sources() {
    let s: orbyte_core::state::State = serde_json::from_str(include_str!("data/pages-state.json")).unwrap();
    let p = s.pages();
    assert_eq!(p.iter().map(|p| (p.kind.as_str(), p.w)).collect::<Vec<_>>(), [("alert", 900), ("chat", 460), ("browser", 1280), ("lottie", 600)]);
    assert!(p[0].opt["off"][0] == "redeem" && p[2].css.contains("red") && p[2].url.starts_with("https://"));
    assert!(s.adapt && !s.keep && !s.splits_vod());
}

/// A round camera, styled in the interface.
#[test]
fn understands_source_looks() {
    let s: orbyte_core::state::State = serde_json::from_str(include_str!("data/look-state.json")).unwrap();
    let q = s.quads(&s.scene, false);
    let k = &q.last().unwrap().look;
    assert_eq!((k.shape, k.bw, k.bc, k.op), (orbyte_core::look::Shape::Circle, 8.0, [1.0; 3], 100.0));
}

/// Real B-frames: pictures arrive out of order and must play back in order, on time.
#[test]
fn records_b_frames_in_order() {
    if !have() {
        return;
    }
    let src = std::env::temp_dir().join("orbyte-b-src.mp4");
    let src = src.to_str().unwrap();
    let run = |a: &[&str]| Command::new("ffmpeg").args(["-v", "error", "-y"]).args(a).output().unwrap().stdout;
    run(&["-f", "lavfi", "-i", "testsrc2=s=640x360:r=30:d=6", "-c:v", "libx264", "-bf", "2", "-x264-params", "aud=1:b-pyramid=1:keyint=60:scenecut=0", "-pix_fmt", "yuv420p", src]);
    let raw = run(&["-i", src, "-c", "copy", "-bsf:v", "h264_mp4toannexb", "-f", "h264", "-"]);
    let o = Command::new("ffprobe").args(["-v", "error", "-show_entries", "packet=pts_time", "-of", "csv=p=0", src]).output().unwrap();
    let shown: Vec<f64> = String::from_utf8(o.stdout).unwrap().lines().filter_map(|l| l.trim_matches(',').parse().ok()).collect();
    let mut units: Vec<Vec<u8>> = vec![];
    for n in h264::nals(&raw) {
        // parameter sets can come before the first marker
        if units.is_empty() || (n[0] & 0x1f == 9 && h264::nals(units.last().unwrap()).iter().any(|n| matches!(n[0] & 0x1f, 1 | 5))) {
            units.push(vec![]);
        }
        let u = units.last_mut().unwrap();
        u.extend([0, 0, 0, 1]);
        u.extend(n);
    }
    assert_eq!((units.len(), shown.len()), (180, 180));
    let slot = |t: f64| (t * 30.0).round() as u64;
    let mut parser = Parser::new(Codec::H264);
    let mut order = h264::Order::new(66_667);
    let mut ring = orbyte_core::replay::Ring::default();
    let (mut last, mut fed, mut late) = (0, 0, 0);
    for (u, t) in units.iter().zip(&shown) {
        // the encoder has been given a few pictures more than it has returned
        while fed < 180 && fed < late + 4 {
            order.put(1_000_000 + fed * 1_000_000 / 30);
            fed += 1;
        }
        late += 1;
        let f = parser.frame(u);
        let (dts, cts) = order.take(1_000_000 + slot(*t) * 1_000_000 / 30, f.key);
        assert!(dts > last && cts < 200_000, "{dts} {last} {cts}");
        last = dts;
        ring.video(dts, cts, f.key, f.data.into(), f.config.as_ref());
    }
    let path = std::env::temp_dir().join("orbyte-b.mp4");
    ring.save(std::fs::File::create(&path).unwrap(), (640, 360), &Aac::new(160).unwrap().asc, 60).unwrap();
    let p = path.to_str().unwrap();
    let d = Command::new("ffmpeg").args(["-v", "warning", "-xerror", "-i", p, "-an", "-f", "null", "-"]).output().unwrap();
    assert!(d.status.success() && d.stderr.is_empty(), "{}", String::from_utf8_lossy(&d.stderr));
    let o = Command::new("ffprobe").args(["-v", "error", "-select_streams", "v", "-show_entries", "frame=pts_time,pict_type", "-of", "csv=p=0", p]).output().unwrap();
    let out = String::from_utf8(o.stdout).unwrap();
    let t: Vec<f64> = out.lines().filter_map(|l| l.split(',').find_map(|x| x.parse().ok())).collect();
    assert_eq!(t.len(), 180);
    assert!(out.matches('B').count() > 60);
    assert!(t.windows(2).all(|w| (w[1] - w[0] - 1.0 / 30.0).abs() < 0.002), "steady: {t:?}");
}

/// A clip buffer and a live stream hold the same bytes once, not twice.
#[test]
fn shares_video_memory() {
    let tag = flv::video_frame(Codec::H264, &vec![7; 50_000], true, 0);
    let mut ring = orbyte_core::replay::Ring::new(10);
    let body = tag.slice(flv::head_len(Codec::H264)..);
    assert_eq!(body.as_ptr(), tag[5..].as_ptr());
    for i in 0..1200u64 {
        ring.video(i * 33_333, 0, i % 60 == 0, body.clone(), None);
    }
    assert!((15.0..=15.2).contains(&(ring.bytes() as f64 / 50_000.0 / 30.0)), "{}", ring.bytes()); // 10 s and a little spare
}

/// Keyframes, effort and usage settings, as the interface saves them.
#[test]
fn understands_performance_settings() {
    let s: orbyte_core::state::State = serde_json::from_str(include_str!("data/perf-state.json")).unwrap();
    assert_eq!((s.kf, s.bframes, s.effort.as_str(), s.pfps, s.eco), (1, true, "balanced", 30, true));
    assert_eq!((s.out.l.size(), s.out.l.kbps(), s.hold()), ((1664, 936), 6000, 30));
    // saved by an older version
    let s: orbyte_core::state::State = serde_json::from_str(include_str!("data/look-state.json")).unwrap();
    assert_eq!((s.kf, s.pfps, s.eco), (2, 30, true));
}

/// HEVC (with B-frames) and AV1, made by other encoders: recorded, and streamed over Enhanced RTMP.
#[tokio::test(flavor = "multi_thread")]
async fn records_and_streams_hevc_and_av1() {
    if !have() {
        return;
    }
    for (codec, name, enc, fmt) in [(Codec::Hevc, "hevc", vec!["libx265", "-preset", "ultrafast", "-x265-params", "log-level=none:aud=1:repeat-headers=1:bframes=0:keyint=30"], "hevc"), (Codec::Av1, "av1", vec!["libsvtav1", "-preset", "12", "-g", "30", "-svtav1-params", "pred-struct=1"], "ivf")] {
        let mut a = vec!["-v", "error", "-f", "lavfi", "-i", "testsrc2=s=640x360:r=30:d=4", "-pix_fmt", "yuv420p", "-c:v"];
        a.extend(&enc);
        a.extend(["-f", fmt, "-"]);
        let out = Command::new("ffmpeg").args(&a).output().unwrap();
        if out.stdout.is_empty() {
            eprintln!("skipped {name}: {}", String::from_utf8_lossy(&out.stderr));
            continue;
        }
        let raw = out.stdout;
        let mut units: Vec<Vec<u8>> = vec![];
        if codec == Codec::Hevc {
            for n in h264::nals(&raw) {
                if n[0] >> 1 & 63 == 35 {
                    units.push(vec![]);
                }
                let u = units.last_mut().unwrap();
                u.extend([0, 0, 0, 1]);
                u.extend(n);
            }
        } else {
            let mut at = 32;
            while at + 12 <= raw.len() {
                let n = u32::from_le_bytes(raw[at..at + 4].try_into().unwrap()) as usize;
                units.push(raw[at + 12..at + 12 + n].to_vec());
                at += 12 + n;
            }
        }
        assert_eq!(units.len(), 120, "{name}");
        let mut p = Parser::new(codec);
        let f: Vec<Frame> = units.iter().map(|u| p.frame(u)).collect();
        assert!(f[0].key && f[0].config.is_some() && !f[1].key && f[30].key && f[30].config.is_some(), "{name}");
        let path = std::env::temp_dir().join(format!("orbyte-{name}.mp4"));
        let mut m = Mp4::new(std::fs::File::create(&path).unwrap(), 640, 360, Aac::new(160).unwrap().asc);
        for (i, x) in f.iter().enumerate() {
            m.video(i as u64 * 1_000_000 / FPS, 0, x.key, x.data.clone().into(), x.config.as_ref()).unwrap();
        }
        m.finish().unwrap();
        let s = probe(path.to_str().unwrap());
        assert_eq!((field(&s, name, "nb_read_frames"), field(&s, name, "width")), (120.0, 640.0), "{s}");

        // ffmpeg plays the part of YouTube
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let got = std::env::temp_dir().join(format!("orbyte-{name}-rtmp.mkv"));
        let mut srv = Command::new("ffmpeg").args(["-v", "error", "-y", "-listen", "1", "-i", &format!("rtmp://127.0.0.1:{port}/live/key"), "-c", "copy", got.to_str().unwrap()]).stderr(Stdio::null()).spawn().unwrap();
        tokio::time::sleep(Duration::from_millis(700)).await;
        let live = Live::start(&tokio::runtime::Handle::current(), vec![Destination { name: "T".into(), url: format!("rtmp://127.0.0.1:{port}/live"), key: "key".into(), enabled: true, vod: false, modern: true }], std::sync::Arc::new(|_| {}));
        live.packet(Kind::Data, 0, flv::metadata(codec, 640, 360, 30, 2000, 160));
        live.packet(Kind::Video, 0, flv::video_header(f[0].config.as_ref().unwrap()));
        let t0 = Instant::now();
        for (i, x) in f.iter().enumerate() {
            let ts = i as u64 * 1000 / FPS;
            tokio::time::sleep(Duration::from_millis(ts).saturating_sub(t0.elapsed())).await;
            live.packet(Kind::Video, ts as u32, flv::video_frame(codec, &x.data, x.key, 0));
        }
        live.end();
        let t = Instant::now();
        while srv.try_wait().unwrap().is_none() && t.elapsed() < Duration::from_secs(12) {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        let _ = srv.kill();
        let s = probe(got.to_str().unwrap());
        assert!(field(&s, name, "nb_read_frames") >= 100.0, "{s}");
    }
}

/// Plugin overlays, video files, formats and the camera, as the interface saves them.
#[test]
fn understands_plugins_and_videos() {
    let s: orbyte_core::state::State = serde_json::from_str(include_str!("data/plugin-state.json")).unwrap();
    let p = s.pages().into_iter().find(|p| p.kind == "plugin").unwrap();
    assert_eq!((p.w, p.h, p.opt["plugin"].as_str(), p.opt["page"].as_str()), (420, 130, Some("death-counter"), Some("overlay.html")));
    let q = s.quads(&s.scene, false).into_iter().find(|q| q.kind == "video").unwrap();
    let v = s.video(&q.source).unwrap();
    assert_eq!((v.path.as_str(), v.repeat, v.sound, v.end.as_str()), ("C:\\v\\intro.mp4", false, true, "hide"));
    assert_eq!((s.codec.as_str(), s.vcam.on), ("H.264", false));
}

/// Every plugin that comes with Orbyte loads.
#[test]
fn bundled_plugins_load() {
    let d = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/plugin/samples");
    let l = orbyte_core::plugins::list(&d);
    assert_eq!(l.len(), 8);
    for (name, m, _) in l {
        assert!(m.is_ok(), "{name}: {m:?}");
    }
}

/// A recording with the mix and two separate sounds, for editing.
#[test]
fn records_separate_sounds() {
    if !have() {
        return;
    }
    let f = frames(4);
    let mut aac: Vec<Aac> = (0..3).map(|_| Aac::new(160).unwrap()).collect();
    let path = std::env::temp_dir().join("orbyte-tracks.mp4");
    let mut m = Mp4::new(std::fs::File::create(&path).unwrap(), 640, 360, aac[0].asc.clone()).with_tracks(vec!["Mic".into(), "Game é".into()]);
    let mut made = [0u64; 3];
    for (i, fr) in f.iter().enumerate() {
        m.video(i as u64 * 1_000_000 / FPS, 0, fr.key, fr.data.clone().into(), fr.config.as_ref()).unwrap();
        for k in 0..3 {
            if k == 2 && i < 60 {
                continue; // a sound that starts late
            }
            for a in aac[k].push(&tone(i as u64 * 1600, 1600)) {
                m.audio_on(k, (made[k] + if k == 2 { 93 } else { 0 }) * 1024, a.into());
                made[k] += 1;
            }
        }
    }
    m.finish().unwrap();
    let p = path.to_str().unwrap();
    let o = Command::new("ffprobe").args(["-v", "error", "-show_entries", "stream=index,codec_type,start_time:stream_disposition=default:stream_tags=handler_name", "-of", "compact", p]).output().unwrap();
    let s = String::from_utf8(o.stdout).unwrap();
    assert!(o.stderr.is_empty() && s.matches("codec_type=audio").count() == 3 && s.contains("Mic") && s.contains("Game é"), "{s}");
    for k in 0..3 {
        let d = Command::new("ffmpeg").args(["-v", "warning", "-xerror", "-i", p, "-map", &format!("0:a:{k}"), "-f", "null", "-"]).output().unwrap();
        assert!(d.status.success() && d.stderr.is_empty(), "{k}: {}", String::from_utf8_lossy(&d.stderr));
    }
}

/// Marks answer when viewers get to them, with the time in the stream's own video.
#[tokio::test(flavor = "multi_thread")]
async fn marks_follow_the_delay() {
    let live = Live::start(&tokio::runtime::Handle::current(), vec![], std::sync::Arc::new(|m| println!("{m}")));
    let live = std::sync::Arc::new(live);
    let (l, t0) = (live.clone(), Instant::now());
    let feed = tokio::spawn(async move {
        for i in 0..330u64 {
            let ts = i * 1000 / 30;
            tokio::time::sleep_until((t0 + Duration::from_millis(ts)).into()).await;
            let key = i % 15 == 0;
            let d = if key { key_frame() } else { flv::video_frame(Codec::H264, &[0, 0, 0, 2, 0x41, 1], false, 0) };
            l.packet(Kind::Video, ts as u32, d);
        }
    });
    let till = |ms: u64| tokio::time::sleep_until((t0 + Duration::from_millis(ms)).into());
    let near = |a: u64, b: u64| assert!(a.abs_diff(b) < 350, "{a} should be about {b}");
    let waited = || t0.elapsed().as_millis() as u64;

    till(1000).await;
    near(live.mark().await.unwrap().unwrap(), 1000);
    near(waited(), 1000);

    // Four seconds behind: viewers see it that much later, and so does the video they're watching.
    till(4600).await;
    live.set_delay(4, "Rewind");
    till(5000).await;
    let at = live.mark().await.unwrap().unwrap();
    near(waited(), 9000);
    near(at, 9000);

    // Removing the delay jumps over what was still waiting.
    till(9200).await;
    let gone = live.mark();
    till(9800).await;
    live.set_delay(0, "Rewind");
    assert_eq!(gone.await.unwrap(), None);
    till(10_500).await;
    // Video starts again at a keyframe, and those are half a second apart here.
    let at = live.mark().await.unwrap().unwrap();
    assert!(at.abs_diff(10_500) < 600, "{at} should be about 10500");

    // Marked right as the stream ends.
    feed.await.unwrap();
    live.end();
    let end = live.mark();
    assert!(tokio::time::timeout(Duration::from_secs(3), end).await.unwrap().is_ok());
}
