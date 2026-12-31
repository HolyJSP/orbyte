//! Finds the pictures, videos and pages an OBS setup uses, also after they were moved, and reads how big they are
//! without decoding them.
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Found {
    pub path: String,
    /// It wasn't where OBS said.
    pub moved: bool,
    pub size: Option<(f64, f64)>,
}

/// Looks where a file should be, then for the same name in the folders given.
pub struct Finder {
    roots: Vec<PathBuf>,
    /// Lower-case file name to every place it's in. Made the first time something is missing.
    index: RefCell<Option<HashMap<String, Vec<PathBuf>>>>,
    limit: Duration,
    /// Files that weren't found anywhere.
    pub missing: RefCell<HashSet<String>>,
}
const PICTURES: [&str; 7] = ["png", "jpg", "jpeg", "webp", "gif", "bmp", "webm"];
/// Folders with thousands of files that are never overlays.
const SKIP: [&str; 8] = ["node_modules", "appdata", "$recycle.bin", "target", "steamapps", "windows", "program files", "program files (x86)"];

impl Finder {
    pub fn new(roots: Vec<PathBuf>, limit: Duration) -> Finder {
        Finder { roots, index: RefCell::new(None), limit, missing: Default::default() }
    }
    pub fn find(&self, path: &str) -> Option<Found> {
        let p = path.strip_prefix("file:///").map_or_else(|| path.to_string(), unescape);
        // A slideshow can point at a folder.
        if Path::new(&p).is_dir() {
            let mut l: Vec<PathBuf> = std::fs::read_dir(&p).into_iter().flatten().flatten().map(|f| f.path()).filter(|f| PICTURES.contains(&end(f).as_str())).collect();
            l.sort();
            return l.first().map(|f| found(f, false));
        }
        if Path::new(&p).is_file() {
            return Some(found(Path::new(&p), false));
        }
        let parts: Vec<String> = p.split(['/', '\\']).filter(|x| !x.is_empty()).map(str::to_lowercase).collect();
        let mut index = self.index.borrow_mut();
        let all = index.get_or_insert_with(|| walk(&self.roots, self.limit));
        // The place whose folders look most like the old ones.
        let same = |f: &Path| f.iter().rev().zip(parts.iter().rev()).take_while(|(a, b)| a.to_string_lossy().to_lowercase() == **b).count();
        let best = parts.last().and_then(|n| all.get(n)).and_then(|l| l.iter().max_by_key(|f| (same(f), std::cmp::Reverse(f.as_os_str().len()))));
        if best.is_none() {
            self.missing.borrow_mut().insert(p.clone());
        }
        best.map(|f| found(f, true))
    }
}
fn end(f: &Path) -> String {
    f.extension().unwrap_or_default().to_string_lossy().to_lowercase()
}
fn found(f: &Path, moved: bool) -> Found {
    Found { path: f.to_string_lossy().into(), moved, size: size_of(f) }
}
fn unescape(t: &str) -> String {
    let b = t.as_bytes();
    let (mut out, mut i) = (vec![], 0);
    while i < b.len() {
        let code = (b[i] == b'%').then(|| t.get(i + 1..i + 3)).flatten().and_then(|h| u8::from_str_radix(h, 16).ok());
        out.push(code.unwrap_or(b[i]));
        i += if code.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&out).into()
}
/// Every file below these folders by name, nearest folders first, for as long as `limit` allows.
fn walk(roots: &[PathBuf], limit: Duration) -> HashMap<String, Vec<PathBuf>> {
    let (start, mut out) = (Instant::now(), HashMap::<String, Vec<PathBuf>>::new());
    let mut todo: std::collections::VecDeque<(PathBuf, u8)> = roots.iter().map(|r| (r.clone(), 0)).collect();
    let mut seen = HashSet::new();
    while let Some((d, deep)) = todo.pop_front() {
        if start.elapsed() > limit {
            break;
        }
        if !seen.insert(d.clone()) {
            continue;
        }
        for f in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let name = f.file_name().to_string_lossy().to_lowercase();
            // Links aren't followed, so this can't go in circles.
            match f.file_type() {
                Ok(t) if t.is_dir() => {
                    if deep < 7 && !name.starts_with('.') && !SKIP.contains(&name.as_str()) {
                        todo.push_back((f.path(), deep + 1));
                    }
                }
                Ok(t) if t.is_file() => out.entry(name).or_default().push(f.path()),
                _ => {}
            }
        }
    }
    out
}

/// Width and height from the first part of a file.
pub fn size_of(f: &Path) -> Option<(f64, f64)> {
    use std::io::{Read, Seek, SeekFrom};
    let mut r = std::fs::File::open(f).ok()?;
    let mut b = vec![];
    r.by_ref().take(256 * 1024).read_to_end(&mut b).ok()?;
    size(&b).or_else(|| {
        // An MP4 can keep its header at the end.
        if b.get(4..8) != Some(b"ftyp") {
            return None;
        }
        let len = r.seek(SeekFrom::End(0)).ok()?;
        r.seek(SeekFrom::Start(len.saturating_sub(4 << 20))).ok()?;
        b.clear();
        r.take(4 << 20).read_to_end(&mut b).ok()?;
        mp4(&b)
    })
}
fn size(b: &[u8]) -> Option<(f64, f64)> {
    let be = |i: usize| b.get(i..i + 4).map(|x| u32::from_be_bytes(x.try_into().unwrap()));
    let le = |i: usize| b.get(i..i + 2).map(|x| u16::from_le_bytes(x.try_into().unwrap()) as u32);
    let (w, h) = match b {
        [0x89, b'P', b'N', b'G', ..] => (be(16)?, be(20)?),
        [b'G', b'I', b'F', ..] => (le(6)?, le(8)?),
        [b'B', b'M', ..] => (le(18)? | le(20)? << 16, (le(22)? | le(24)? << 16) as i32 as i64).pipe(|(w, h)| (w, h.unsigned_abs() as u32)),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => match b.get(12..16)? {
            b"VP8X" => (1 + (le(24)? | (b[26] as u32) << 16), 1 + (le(27)? | (*b.get(29)? as u32) << 16)),
            b"VP8L" => {
                let v = le(21)? | le(23)? << 16;
                (1 + (v & 0x3fff), 1 + (v >> 14 & 0x3fff))
            }
            _ => (le(26)? & 0x3fff, le(28)? & 0x3fff),
        },
        [0xff, 0xd8, ..] => return jpeg(b),
        [0x1a, 0x45, 0xdf, 0xa3, ..] => return webm(b),
        _ if b.get(4..8) == Some(b"ftyp") => return mp4(b),
        _ => return None,
    };
    sane(w, h)
}
trait Pipe: Sized {
    fn pipe<T>(self, f: impl FnOnce(Self) -> T) -> T {
        f(self)
    }
}
impl<T> Pipe for T {}
fn sane(w: u32, h: u32) -> Option<(f64, f64)> {
    ((1..=32768).contains(&w) && (1..=32768).contains(&h)).then_some((w as f64, h as f64))
}
fn jpeg(b: &[u8]) -> Option<(f64, f64)> {
    let mut i = 2;
    loop {
        while *b.get(i)? == 0xff && *b.get(i + 1)? == 0xff {
            i += 1;
        }
        let (m, len) = (*b.get(i + 1)?, (*b.get(i + 2)? as usize) << 8 | *b.get(i + 3)? as usize);
        if b[i] != 0xff {
            return None;
        }
        if (0xc0..=0xcf).contains(&m) && ![0xc4, 0xc8, 0xcc].contains(&m) {
            let n = |k: usize| Some((*b.get(i + k)? as u32) << 8 | *b.get(i + k + 1)? as u32);
            return sane(n(7)?, n(5)?);
        }
        i += 2 + len;
    }
}
/// PixelWidth (B0) and PixelHeight (BA), close together in the track's video settings.
fn webm(b: &[u8]) -> Option<(f64, f64)> {
    let num = |i: usize| {
        let n = (*b.get(i)? & 0x7f) as usize;
        (b[i] & 0x80 != 0 && (1..=3).contains(&n)).then(|| b.get(i + 1..i + 1 + n).map(|x| (x.iter().fold(0u32, |a, c| a << 8 | *c as u32), i + 1 + n))).flatten()
    };
    (0..b.len()).filter(|i| b[*i] == 0xb0).find_map(|i| {
        let (w, next) = num(i + 1)?;
        let j = (next..(next + 24).min(b.len())).find(|j| b[*j] == 0xba && num(j + 1).is_some())?;
        sane(w, num(j + 1)?.0).filter(|s| s.0 >= 16.0 && s.1 >= 16.0)
    })
}
/// The first track header with a picture size.
fn mp4(b: &[u8]) -> Option<(f64, f64)> {
    b.windows(4).enumerate().filter(|(_, w)| w == b"tkhd").find_map(|(i, _)| {
        let at = i + 4 + if *b.get(i + 4)? == 1 { 88 } else { 76 };
        let n = |k: usize| Some(u32::from_be_bytes(b.get(k..k + 4)?.try_into().ok()?) >> 16);
        sane(n(at)?, n(at + 4)?)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn png(w: u32, h: u32) -> Vec<u8> {
        [b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".as_slice(), &w.to_be_bytes(), &h.to_be_bytes()].concat()
    }
    #[test]
    fn reads_sizes() {
        assert_eq!(size(&png(1920, 1080)), Some((1920.0, 1080.0)));
        assert_eq!(size(b"GIF89a\x40\x01\xf0\x00"), Some((320.0, 240.0)));
        assert_eq!(size(&[b"BM".as_slice(), &[0; 16], &640u32.to_le_bytes(), &(-480i32).to_le_bytes()].concat()), Some((640.0, 480.0)));
        assert_eq!(size(b"\xff\xd8\xff\xe0\0\x04ab\xff\xc2\0\x11\x08\x02\xd0\x05\0\x03"), Some((1280.0, 720.0)));
        assert_eq!(size(b"RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0\0\0\0\0\x7f\x07\0\x37\x04\0"), Some((1920.0, 1080.0)));
        assert_eq!(size(b"\x1a\x45\xdf\xa3junk\xb0\x82\x07\x80\xba\x82\x04\x38"), Some((1920.0, 1080.0)));
        let mut m = b"\0\0\0\x18ftypisom\0\0\0\0tkhd\0".to_vec();
        m.extend([0; 75]);
        m.extend([0x02, 0x80, 0, 0, 0x01, 0x68, 0, 0]);
        assert_eq!(size(&m), Some((640.0, 360.0)));
        for bad in [&b""[..], b"\x89PNG", b"\xff\xd8", b"\xff\xd8\xff\xe0\0\0", b"RIFF\0\0\0\0WEBP", b"GIF89a", b"text"] {
            assert_eq!(size(bad), None);
        }
    }
    #[test]
    fn finds_what_was_moved() {
        let d = std::env::temp_dir().join(format!("orbyte-find-{}", std::process::id()));
        let put = |p: &str, w| {
            let f = d.join(p);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(&f, png(w, 100)).unwrap();
            f.to_string_lossy().to_string()
        };
        let (here, wrong, right) = (put("here/A frame.png", 1), put("new/other/frame.png", 2), put("new/Overlays/Game/Frame.PNG", 3));
        let f = Finder::new(vec![d.join("new")], Duration::from_secs(5));
        assert_eq!(f.find(&here), Some(Found { path: here.clone(), moved: false, size: Some((1.0, 100.0)) }));
        assert_eq!(f.find(&format!("file:///{}", here.trim_start_matches('/').replace(' ', "%20"))).is_some(), cfg!(windows));
        let got = f.find("C:/Users/old/Desktop/overlays/game/frame.png").unwrap();
        assert_eq!((got.path, got.moved), (right, true));
        assert_eq!(f.find("D:\\x\\other\\frame.png").unwrap().path, wrong);
        let was = f.missing.borrow().len();
        assert!(f.find("C:/gone.png").is_none() && f.find("C:/gone.png").is_none());
        assert_eq!(f.missing.borrow().len(), was + 1); // the same file counts once
        assert_eq!(f.find(&d.join("here").to_string_lossy()).unwrap().path, here); // a folder of slides
        std::fs::remove_dir_all(&d).unwrap();
    }
}
