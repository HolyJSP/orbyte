//! The log file. It never grows past two files of 2 MB, however long Orbyte is open, and something that goes wrong
//! 60 times a second is written once with a count. Writing to the disk that often would make things worse.
use std::collections::VecDeque;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const MAX: u64 = 2_000_000;
const AGAIN: Duration = Duration::from_secs(10);

pub struct Log {
    path: PathBuf,
    file: Option<std::fs::File>,
    size: u64,
    /// The last few messages: when each was written, and how often it was left out since.
    seen: VecDeque<(String, Instant, u32)>,
}

impl Log {
    pub fn open(path: &Path) -> Log {
        let mut l = Log { path: path.into(), file: None, size: 0, seen: VecDeque::new() };
        l.start();
        l
    }
    fn start(&mut self) {
        self.file = std::fs::OpenOptions::new().create(true).append(true).open(&self.path).ok();
        self.size = self.file.as_ref().and_then(|f| f.metadata().ok()).map_or(0, |m| m.len());
    }
    fn put(&mut self, line: String) {
        if self.size + line.len() as u64 > MAX {
            self.file = None; // Windows doesn't rename a file that's open
            let old = self.path.with_extension("old.log");
            let _ = std::fs::remove_file(&old);
            let _ = std::fs::rename(&self.path, old);
            self.start();
            self.size = 0; // if it couldn't be moved, try again after another 2 MB and not at every line
        }
        if let Some(f) = &mut self.file {
            let _ = f.write_all(line.as_bytes());
        }
        self.size += line.len() as u64;
    }
    /// `clock` is the time of day to write.
    pub fn say(&mut self, clock: &str, m: &str) {
        self.say_at(clock, m, Instant::now())
    }
    fn say_at(&mut self, clock: &str, m: &str, now: Instant) {
        if let Some(s) = self.seen.iter_mut().find(|s| s.0 == m && now.duration_since(s.1) < AGAIN) {
            s.2 += 1;
            return;
        }
        // Say how often the others were left out, now that their ten seconds are over.
        let over: Vec<_> = self.seen.iter().filter(|s| now.duration_since(s.1) >= AGAIN).cloned().collect();
        self.seen.retain(|s| now.duration_since(s.1) < AGAIN);
        for (t, _, n) in over.into_iter().filter(|s| s.2 > 0) {
            self.put(format!("{clock} {t} ({n} more in 10 seconds)\n"));
        }
        self.put(format!("{clock} {m}\n"));
        if self.seen.len() >= 16 {
            self.seen.pop_front();
        }
        self.seen.push_back((m.into(), now, 0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_small_and_says_things_once() {
        let d = std::env::temp_dir().join(format!("orbyte-log-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("orbyte.log");
        let (mut l, t) = (Log::open(&p), Instant::now());
        // An hour of a picture lost 60 times a second.
        for i in 0..3600 * 60u64 {
            l.say_at("1", "Frame lost", t + Duration::from_micros(i * 16_667));
        }
        let s = std::fs::read_to_string(&p).unwrap();
        assert!(s.lines().count() <= 721, "{}", s.lines().count());
        assert!(s.contains("Frame lost (599 more in 10 seconds)") || s.contains("Frame lost (600 more in 10 seconds)"), "{}", &s[..200]);
        // Different things are all written, in order.
        l.say_at("2", "one", t);
        l.say_at("2", "two", t);
        assert!(std::fs::read_to_string(&p).unwrap().ends_with("2 one\n2 two\n"));
        // However much there is to say, it's two files of 2 MB.
        for i in 0..60_000 {
            l.say_at("3", &format!("{i} {}", "x".repeat(100)), t + Duration::from_secs(9999));
        }
        let size = |n: &str| std::fs::metadata(d.join(n)).unwrap().len();
        assert!(size("orbyte.log") <= MAX && size("orbyte.old.log") <= MAX);
        assert!(std::fs::read_to_string(&p).unwrap().contains("59999 "));
        std::fs::remove_dir_all(d).unwrap();
    }
}
