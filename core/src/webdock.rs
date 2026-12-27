//! Web pages people add themselves, as a dock or an overlay: a website, a page from their PC, or HTML they paste.
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use url::Host;

/// Pages may be on https, or on http when they're on this PC or the home network.
pub fn allowed(url: &str) -> bool {
    let Ok(u) = reqwest::Url::parse(url) else { return false };
    match u.scheme() {
        "https" => u.host_str().is_some(),
        "http" => match u.host() {
            Some(Host::Domain(d)) => d == "localhost" || d.ends_with(".local") || d.ends_with(".localhost"),
            Some(Host::Ipv4(a)) => a.is_loopback() || a.is_private(),
            Some(Host::Ipv6(a)) => a.is_loopback(),
            None => false,
        },
        _ => false,
    }
}

/// What web pages are made of. A page can't read anything else kept in its folder.
const WEB: [&str; 24] = ["html", "htm", "css", "js", "mjs", "json", "svg", "png", "jpg", "jpeg", "webp", "gif", "ico", "woff", "woff2", "ttf", "otf", "mp3", "wav", "ogg", "mp4", "webm", "wasm", "avif"];
/// Overlays often show a score or song name another program writes to a text file.
const NOTES: [&str; 3] = ["txt", "csv", "xml"];

/// The page itself, or a file beside it, never anything outside its folder.
fn find(page: &Path, path: &str, notes: bool) -> Option<(&'static str, PathBuf)> {
    let name = decode(path.trim_start_matches('/'))?;
    let dir = page.parent()?.canonicalize().ok()?;
    let f = if name.is_empty() { page.canonicalize().ok()? } else { dir.join(name).canonicalize().ok()? };
    let kind = f.extension()?.to_str()?.to_ascii_lowercase();
    let ok = WEB.contains(&kind.as_str()) || notes && NOTES.contains(&kind.as_str());
    if !ok || !f.starts_with(&dir) || !f.is_file() {
        return None;
    }
    let mime = match kind.as_str() {
        "htm" => "text/html; charset=utf-8",
        "ico" => "image/x-icon",
        "avif" => "image/avif",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "wasm" => "application/wasm",
        "txt" | "csv" => "text/plain; charset=utf-8",
        "xml" => "text/xml; charset=utf-8",
        k => crate::plugins::mime(&format!("x.{k}")),
    };
    Some((mime, f))
}

/// Answers a request from a dock that shows a file.
pub fn serve(page: &Path, path: &str) -> Option<(&'static str, Vec<u8>)> {
    let (mime, f) = find(page, path, false)?;
    Some((mime, std::fs::read(f).ok()?))
}

pub struct Reply {
    pub mime: &'static str,
    pub body: Vec<u8>,
    /// First byte, last byte and the whole size, when only a part was asked for.
    pub part: Option<(u64, u64, u64)>,
}
/// Answers a request from an overlay. Videos are read in parts ("bytes=0-"), so a long one can
/// start at once and loop.
pub fn overlay(page: &Path, path: &str, range: &str) -> Option<Reply> {
    let (mime, f) = find(page, path, true)?;
    let mut f = std::fs::File::open(f).ok()?;
    let size = f.metadata().ok()?.len();
    let (mut body, mut part) = (vec![], None);
    if let Some((a, b)) = range.strip_prefix("bytes=").and_then(|r| r.split_once('-')).filter(|_| size > 0) {
        let (a, b) = match (a.parse::<u64>(), b.parse::<u64>()) {
            (Ok(a), b) => (a, b.unwrap_or(size - 1)),
            (Err(_), Ok(n)) => (size.saturating_sub(n), size - 1), // "bytes=-500": the end of the file
            _ => return None,
        };
        let b = b.min(size - 1).min(a.saturating_add(4 << 20));
        if a > b {
            return None;
        }
        f.seek(SeekFrom::Start(a)).ok()?;
        f.take(b - a + 1).read_to_end(&mut body).ok()?;
        part = Some((a, b, size));
    } else {
        f.read_to_end(&mut body).ok()?;
    }
    Some(Reply { mime, body, part })
}

/// When a page, or its styles and scripts, last changed. Looks in its folder and one level down.
pub fn edited(page: &Path) -> Option<SystemTime> {
    let mut last = std::fs::metadata(page).ok()?.modified().ok()?;
    let (mut todo, mut left) = (vec![(page.parent()?.to_path_buf(), 0)], 500);
    while let Some((d, deep)) = todo.pop() {
        for f in std::fs::read_dir(d).into_iter().flatten().flatten() {
            left -= 1;
            if left < 0 {
                return Some(last);
            }
            let (p, Ok(m)) = (f.path(), f.metadata()) else { continue };
            if m.is_dir() {
                if deep == 0 {
                    todo.push((p, 1));
                }
            } else if p.extension().and_then(|e| e.to_str()).is_some_and(|e| ["css", "js", "mjs"].contains(&e)) {
                last = last.max(m.modified().unwrap_or(last));
            }
        }
    }
    Some(last)
}

fn decode(s: &str) -> Option<String> {
    let (b, mut o, mut i) = (s.as_bytes(), vec![], 0);
    while i < b.len() {
        if b[i] == b'%' {
            o.push(u8::from_str_radix(std::str::from_utf8(b.get(i + 1..i + 3)?).ok()?, 16).ok()?);
            i += 3;
        } else {
            o.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(o).ok().filter(|s| !s.contains(['\0', '\\', ':']))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_safe_addresses() {
        for u in ["https://twitch.tv/x", "http://localhost:3000", "http://127.0.0.1:7474/a", "http://192.168.1.9", "http://[::1]:80/"] {
            assert!(allowed(u), "{u}");
        }
        for u in ["http://example.com", "file:///c:/x", "javascript:alert(1)", "orbyte://localhost", "http://8.8.8.8", "http://localhost.evil.com", "https://", ""] {
            assert!(!allowed(u), "{u}");
        }
    }
    #[test]
    fn stays_in_its_folder() {
        let d = std::env::temp_dir().join("orbyte-webdock");
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("dock/my pics")).unwrap();
        for (f, t) in [("secret.json", "no"), ("dock/page.html", "<h1>"), ("dock/a.css", "b{}"), ("dock/my pics/a.png", "p"), ("dock/passwords.txt", "no")] {
            std::fs::write(d.join(f), t).unwrap();
        }
        let p = d.join("dock/page.html");
        assert_eq!(serve(&p, "/").unwrap(), ("text/html; charset=utf-8", b"<h1>".to_vec()));
        assert_eq!(serve(&p, "/a.css").unwrap().1, b"b{}");
        assert_eq!(serve(&p, "/my%20pics/a.png").unwrap().0, "image/png");
        for bad in ["/../secret.json", "/%2e%2e/secret.json", "/..%5csecret.json", "/passwords.txt", "/nope.css", "/%zz", "/C:/x.html"] {
            assert!(serve(&p, bad).is_none(), "{bad}");
        }
        // Overlays may also read text files beside them, and videos in parts.
        assert_eq!(overlay(&p, "/passwords.txt", "").unwrap().body, b"no");
        assert!(overlay(&p, "/../secret.json", "").is_none() && overlay(&p, "/%2e%2e/secret.json", "bytes=0-").is_none());
        let r = |r: &str| overlay(&p, "/a.css", r).map(|x| (String::from_utf8(x.body).unwrap(), x.part));
        assert_eq!(r("bytes=1-1"), Some(("{".into(), Some((1, 1, 3)))));
        assert_eq!(r("bytes=1-"), Some(("{}".into(), Some((1, 2, 3)))));
        assert_eq!(r("bytes=-2"), Some(("{}".into(), Some((1, 2, 3)))));
        assert_eq!((r("bytes=9-"), r("")), (None, Some(("b{}".into(), None))));
        let was = edited(&p).unwrap();
        let f = std::fs::File::options().write(true).open(d.join("dock/a.css")).unwrap();
        f.set_modified(was + std::time::Duration::from_secs(60)).unwrap();
        assert!(edited(&p).unwrap() > was && edited(&d.join("gone.html")).is_none());
    }
}
