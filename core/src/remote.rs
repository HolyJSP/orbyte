//! Control Orbyte from a phone or a Stream Deck: a tiny web server on your own network.
//! Every address needs the secret code, and it can only press buttons, never read keys or settings.
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Semaphore;
use tokio::time::timeout;

const PAGE: &str = include_str!("remote.html");
pub const PORT: u16 = 7474;

pub struct Remote {
    pub code: String,
    /// What the phone shows, as JSON.
    pub state: Arc<dyn Fn() -> String + Send + Sync>,
    pub press: Arc<dyn Fn(String) + Send + Sync>,
}

#[derive(Debug, PartialEq)]
enum Reply {
    Page,
    State,
    Press(String),
    No(u16),
}

fn query<'a>(q: &'a str, k: &str) -> &'a str {
    q.split('&').find_map(|p| p.strip_prefix(k)?.strip_prefix('=')).unwrap_or("")
}
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && !b.is_empty() && a.bytes().zip(b.bytes()).fold(0, |x, (a, b)| x | (a ^ b)) == 0
}

/// `/?k=code` is the phone page, `/state?k=code` what it shows, `/do/<action>?k=code` presses a button.
fn answer(line: &str, code: &str) -> Reply {
    let mut p = line.split(' ');
    let (Some("GET" | "POST"), Some(path)) = (p.next(), p.next()) else { return Reply::No(400) };
    let (path, q) = path.split_once('?').unwrap_or((path, ""));
    if path == "/favicon.ico" {
        return Reply::No(404);
    }
    if !same(query(q, "k"), code) {
        return Reply::No(403);
    }
    match path {
        "/" => Reply::Page,
        "/state" => Reply::State,
        _ => match path.strip_prefix("/do/") {
            Some(a) if !a.is_empty() && a.len() < 60 && a.chars().all(|c| c.is_ascii_alphanumeric() || "-_:".contains(c)) => Reply::Press(a.into()),
            _ => Reply::No(404),
        },
    }
}

async fn serve(mut c: TcpStream, r: &Remote) -> std::io::Result<()> {
    let (mut b, mut n) = (vec![0u8; 8192], 0);
    while !b[..n].windows(4).any(|w| w == b"\r\n\r\n") {
        let k = c.read(&mut b[n..]).await?;
        if k == 0 {
            return Ok(());
        }
        n += k;
        if n == b.len() {
            return Ok(());
        }
    }
    let head = String::from_utf8_lossy(&b[..n]).into_owned();
    let (code, kind, body) = match answer(head.lines().next().unwrap_or(""), &r.code) {
        Reply::Page => ("200 OK", "text/html; charset=utf-8", PAGE.to_string()),
        Reply::State => ("200 OK", "application/json", (r.state)()),
        Reply::Press(a) => {
            (r.press)(a);
            ("200 OK", "text/plain", "ok".into())
        }
        Reply::No(403) => ("403 Forbidden", "text/plain; charset=utf-8", "Open the link from Orbyte, in Settings, Remote.".into()),
        Reply::No(400) => ("400 Bad Request", "text/plain", "".into()),
        Reply::No(_) => ("404 Not Found", "text/plain", "".into()),
    };
    let h = format!("HTTP/1.1 {code}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nX-Frame-Options: DENY\r\nContent-Security-Policy: default-src 'self' 'unsafe-inline'\r\nConnection: close\r\n\r\n", body.len());
    c.write_all(h.as_bytes()).await?;
    c.write_all(body.as_bytes()).await?;
    c.shutdown().await
}

/// `everyone` lets other devices on your network connect; otherwise only this PC can.
pub async fn listen(everyone: bool, port: u16) -> Result<TcpListener, String> {
    let ip = if everyone { Ipv4Addr::UNSPECIFIED } else { Ipv4Addr::LOCALHOST };
    TcpListener::bind(SocketAddr::from((ip, port))).await.map_err(|_| format!("Another program is using port {port}, so the remote couldn't start"))
}
pub async fn run(l: TcpListener, r: Remote) {
    let (r, room) = (Arc::new(r), Arc::new(Semaphore::new(24)));
    loop {
        let Ok((c, _)) = l.accept().await else { continue };
        let (Ok(seat), r) = (room.clone().try_acquire_owned(), r.clone()) else { continue };
        tokio::spawn(async move {
            let _ = timeout(Duration::from_secs(5), serve(c, &r)).await;
            drop(seat);
        });
    }
}

/// This PC's address on your network. Nothing is sent.
pub fn address() -> Option<Ipv4Addr> {
    let u = UdpSocket::bind("0.0.0.0:0").ok()?;
    u.connect("192.0.2.1:9").ok()?;
    match u.local_addr().ok()? {
        SocketAddr::V4(a) if !a.ip().is_loopback() && !a.ip().is_unspecified() => Some(*a.ip()),
        _ => None,
    }
}
pub fn new_code() -> String {
    let mut b = [0u8; 16];
    let _ = ring::rand::SecureRandom::fill(&ring::rand::SystemRandom::new(), &mut b);
    b.iter().map(|x| format!("{x:02x}")).collect()
}
/// Rows of 0 and 1 for the interface to draw.
pub fn qr(text: &str) -> Vec<String> {
    let Ok(q) = qrcodegen::QrCode::encode_text(text, qrcodegen::QrCodeEcc::Medium) else { return vec![] };
    (0..q.size()).map(|y| (0..q.size()).map(|x| if q.get_module(x, y) { '1' } else { '0' }).collect()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    #[test]
    fn needs_the_code() {
        assert_eq!(answer("GET / HTTP/1.1", "abc"), Reply::No(403));
        assert_eq!(answer("GET /?k=abd HTTP/1.1", "abc"), Reply::No(403));
        assert_eq!(answer("GET /?k= HTTP/1.1", ""), Reply::No(403));
        assert_eq!(answer("GET /?k=abc HTTP/1.1", "abc"), Reply::Page);
        assert_eq!(answer("POST /do/scene:game?k=abc HTTP/1.1", "abc"), Reply::Press("scene:game".into()));
        assert_eq!(answer("GET /do/a%22b?k=abc HTTP/1.1", "abc"), Reply::No(404));
        assert_ne!(new_code(), new_code());
        assert!(qr("http://192.168.1.20:7474/?k=abc").len() >= 21);
    }
    #[tokio::test]
    async fn presses_buttons_over_the_network() {
        let l = listen(false, 0).await.unwrap();
        let at = format!("http://{}", l.local_addr().unwrap());
        let got = Arc::new(Mutex::new(vec![]));
        let g = got.clone();
        tokio::spawn(run(l, Remote { code: "abc".into(), state: Arc::new(|| "{\"live\":false}".into()), press: Arc::new(move |a| g.lock().unwrap().push(a)) }));
        let h = reqwest::Client::new();
        assert_eq!(h.get(format!("{at}/do/mute")).send().await.unwrap().status(), 403);
        assert_eq!(h.post(format!("{at}/do/mute?k=abc")).send().await.unwrap().status(), 200);
        assert_eq!(h.get(format!("{at}/state?k=abc")).send().await.unwrap().text().await.unwrap(), "{\"live\":false}");
        assert_eq!(*got.lock().unwrap(), ["mute"]);
    }
}
