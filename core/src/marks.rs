//! Moments marked while live or recording, kept as lists of times to edit from. Each recording and each
//! stream gets a list of its own, because the same moment sits at a different time in each.
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Where a moment is in the stream's video.
#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Spot {
    /// Still held back by the delay, so its place isn't known yet.
    Waiting,
    /// Milliseconds from the start of the stream's video.
    At(u64),
    /// Removing the delay jumped over it, so viewers never saw it.
    Skipped,
}

#[derive(Serialize, Clone, Debug)]
pub struct Mark {
    pub id: u64,
    pub name: String,
    /// Milliseconds into the recording.
    pub rec: Option<u64>,
    pub live: Option<Spot>,
    #[serde(skip)]
    rec_list: Option<PathBuf>,
    #[serde(skip)]
    live_list: Option<PathBuf>,
    #[serde(skip)]
    run: u32,
}

#[derive(Default)]
pub struct Marks {
    all: Vec<Mark>,
    run: u32,
}

/// The list that goes with a recording, right beside it.
pub fn beside(recording: &Path) -> PathBuf {
    recording.with_file_name(format!("{} marks.txt", recording.file_stem().unwrap_or_default().to_string_lossy()))
}

fn clock(ms: u64) -> String {
    let s = ms / 1000;
    format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

impl Marks {
    /// A stream or recording starts after a quiet time, so what's shown starts over. Files stay, and marks
    /// that wait for the last stream's delay still get their time.
    pub fn start_over(&mut self) {
        self.run += 1;
    }
    /// `rec` is the recording and how far it is; `live` is the stream's list.
    pub fn add(&mut self, rec: Option<(&Path, u64)>, live: Option<&Path>) -> u64 {
        let id = self.all.len() as u64 + 1;
        let n = self.now().count() + 1;
        self.all.push(Mark {
            id,
            name: format!("Mark {n}"),
            rec: rec.map(|r| r.1),
            live: live.map(|_| Spot::Waiting),
            rec_list: rec.map(|r| beside(r.0)),
            live_list: live.map(Path::to_path_buf),
            run: self.run,
        });
        id
    }
    pub fn get(&self, id: u64) -> Option<&Mark> {
        self.all.iter().find(|m| m.id == id)
    }
    /// The marks since things last started, oldest first.
    pub fn now(&self) -> impl Iterator<Item = &Mark> {
        self.all.iter().filter(|m| m.run == self.run)
    }
    pub fn place(&mut self, id: u64, spot: Spot) {
        if let Some(m) = self.all.iter_mut().find(|m| m.id == id) {
            m.live = Some(spot);
        }
    }
    pub fn rename(&mut self, id: u64, name: &str) {
        // One line each, so a pasted line break can't split an entry.
        let name = name.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(80).collect::<String>();
        if let (Some(m), false) = (self.all.iter_mut().find(|m| m.id == id), name.is_empty()) {
            m.name = name;
        }
    }
    /// Writes the lists this mark is in.
    pub fn save(&self, id: u64) -> std::io::Result<()> {
        let Some(m) = self.get(id) else { return Ok(()) };
        for f in [&m.rec_list, &m.live_list].into_iter().flatten() {
            if let Some(d) = f.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(f, self.text(f))?;
        }
        Ok(())
    }
    fn text(&self, list: &Path) -> String {
        let line = |m: &Mark| {
            if m.rec_list.as_deref() == Some(list) {
                return Some(format!("{} {}\r\n", clock(m.rec?), m.name));
            }
            if m.live_list.as_deref() != Some(list) {
                return None;
            }
            Some(match m.live? {
                Spot::At(ms) => format!("{} {}\r\n", clock(ms), m.name),
                Spot::Waiting => format!("-:--:-- {} (hadn't reached viewers yet)\r\n", m.name),
                Spot::Skipped => format!("-:--:-- {} (viewers didn't see it, the delay was removed)\r\n", m.name),
            })
        };
        self.all.iter().filter_map(line).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_a_list_for_each_video() {
        let d = std::env::temp_dir().join(format!("orbyte-marks-{}", std::process::id()));
        let (rec, live) = (d.join("Orbyte 2026-01-02 10.00.00.mp4"), d.join("stream marks.txt"));
        let mut m = Marks::default();
        let a = m.add(Some((&rec, 65_900)), Some(&live));
        let b = m.add(None, Some(&live));
        let c = m.add(Some((&rec, 3_725_000)), Some(&live));
        m.place(a, Spot::At(125_000));
        m.place(b, Spot::Skipped);
        m.rename(c, "  Ace\r\non  B ");
        m.rename(c, " \n");
        [a, b, c].iter().for_each(|i| m.save(*i).unwrap());
        let read = |p: &Path| std::fs::read_to_string(p).unwrap();
        assert_eq!(read(&d.join("Orbyte 2026-01-02 10.00.00 marks.txt")), "0:01:05 Mark 1\r\n1:02:05 Ace on B\r\n");
        assert_eq!(read(&live), "0:02:05 Mark 1\r\n-:--:-- Mark 2 (viewers didn't see it, the delay was removed)\r\n-:--:-- Ace on B (hadn't reached viewers yet)\r\n");

        // The next stream starts a new list, while the last one's delayed mark still gets its time.
        m.start_over();
        assert_eq!(m.now().count(), 0);
        let x = m.add(None, Some(&d.join("next.txt")));
        assert_eq!((m.get(x).unwrap().name.as_str(), m.now().count()), ("Mark 1", 1));
        m.place(c, Spot::At(3_785_000));
        m.save(c).unwrap();
        assert!(read(&live).ends_with("1:03:05 Ace on B\r\n"));
        assert_eq!(serde_json::to_value(m.get(c).unwrap()).unwrap(), serde_json::json!({ "id": 3, "name": "Ace on B", "rec": 3_725_000, "live": { "at": 3_785_000 } }));
        let _ = std::fs::remove_dir_all(d);
    }
}
