//! The last minute or so of finished video and sound, ready to save as a clip.
use crate::codec::Config;
use crate::mp4::Mp4;
use bytes::Bytes;
use std::collections::VecDeque;
use std::io::{self, Write};
use std::sync::Arc;

const MOST_BYTES: usize = 400 << 20;

#[derive(Clone)]
struct Item {
    us: u64,
    /// Set on video (keyframe, how late it's shown, header); sound has None.
    video: Option<(bool, u32, Arc<Config>)>,
    data: Bytes,
}

#[derive(Clone)]
pub struct Ring {
    /// Seconds to keep. Memory use follows this.
    pub keep: u64,
    q: VecDeque<Item>,
    bytes: usize,
    head: Arc<Config>,
}

impl Default for Ring {
    fn default() -> Self {
        Ring { keep: 60, q: VecDeque::new(), bytes: 0, head: Default::default() }
    }
}

impl Ring {
    pub fn new(keep: u64) -> Ring {
        Ring { keep, ..Default::default() }
    }
    pub fn bytes(&self) -> usize {
        self.bytes
    }
    /// `head` is what players need first, present on keyframes. `avcc` is shared with the stream, not copied.
    pub fn video(&mut self, us: u64, cts: u32, key: bool, avcc: Bytes, head: Option<&Config>) {
        if let Some(h) = head.filter(|h| **h != *self.head) {
            self.clear(); // a different picture size or encoder can't share a file
            self.head = Arc::new(h.clone());
        }
        self.add(Item { us, video: Some((key, cts, self.head.clone())), data: avcc });
    }
    pub fn sound(&mut self, us: u64, aac: Bytes) {
        self.add(Item { us, video: None, data: aac });
    }
    fn add(&mut self, i: Item) {
        let now = i.us;
        // Nothing was made for a while, so what came before isn't part of the same moment.
        if self.q.back().is_some_and(|b| b.us + 2_000_000 < now) {
            let head = std::mem::take(&mut self.head);
            *self = Ring { head, keep: self.keep, ..Default::default() };
        }
        self.bytes += i.data.len();
        self.q.push_back(i);
        while self.q.front().is_some_and(|f| f.us + (self.keep + 5) * 1_000_000 < now || self.bytes > MOST_BYTES) {
            self.bytes -= self.q.pop_front().unwrap().data.len();
        }
    }
    pub fn clear(&mut self) {
        *self = Ring { keep: self.keep, ..Default::default() };
    }

    /// Write the last `secs` as an MP4, starting at a keyframe. Returns its length in seconds.
    pub fn save<W: Write>(&self, w: W, size: (u32, u32), asc: &[u8], secs: u64) -> io::Result<f64> {
        let none = || io::Error::other("There's nothing to save yet");
        let end = self.q.iter().rev().find(|i| i.video.is_some()).ok_or_else(none)?.us;
        let want = end.saturating_sub(secs * 1_000_000);
        let key = |i: &&Item| matches!(i.video, Some((true, ..)));
        // The last keyframe before the wanted moment, or the oldest one there is.
        let from = self.q.iter().filter(key).filter(|i| i.us <= want).last().or(self.q.iter().find(key)).ok_or_else(none)?.us;
        let mut m = Mp4::new(w, size.0, size.1, asc.to_vec());
        let mut pos = 0u64;
        // Sound reaches the ring in its own order, so sort by time.
        let mut all: Vec<&Item> = self.q.iter().filter(|i| i.us >= from).collect();
        all.sort_by_key(|i| (i.us, i.video.is_none()));
        for i in all {
            match &i.video {
                Some((key, cts, head)) => m.video(i.us - from, *cts, *key, i.data.clone(), Some(head))?,
                None => {
                    let at = (i.us - from) * 48 / 1000;
                    if at > pos + 4800 {
                        pos = at;
                    }
                    m.audio(pos, i.data.clone());
                    pos += 1024;
                }
            }
        }
        m.finish()?;
        Ok((end - from) as f64 / 1e6)
    }
}
