//! Sends each encoded picture and sound to whoever wants it: a live stream, a recording, or both.
use orbyte_core::codec::{Codec, Config, Frame};
use orbyte_core::live::Live;
use orbyte_core::media::Kind;
use orbyte_core::{flv, mp4::Mp4, replay::Ring};
use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;
use std::sync::Arc;

pub const AUDIO_KBPS: u32 = 160;

#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub w: u32,
    pub h: u32,
    pub fps: u32,
    pub kbps: u32,
}

pub struct LiveTrack {
    pub live: Arc<Live>,
    base: Option<u64>,
    head: Config,
    /// Some site here only takes H.264.
    pub plain: bool,
}

pub struct RecTrack {
    pub path: PathBuf,
    mp4: Option<Mp4<BufWriter<File>>>,
    /// Clock time that counts as zero in the file. None until the first keyframe.
    base: Option<u64>,
    last: u64,
    /// Channels with a track of their own, and where each has got to.
    each: Vec<(String, u64)>,
    audio_pos: u64,
    pub paused: bool,
    resume: bool,
    pub error: Option<String>,
}

#[derive(Default)]
pub struct Track {
    pub live: Option<LiveTrack>,
    pub rec: Option<RecTrack>,
    /// The last minute, for clips.
    pub ring: Ring,
    pub size: (u32, u32),
    pub codec: Codec,
    /// Make video even when not live or recording, so clips are always ready.
    pub keep: bool,
}

impl LiveTrack {
    pub fn new(live: Arc<Live>, plain: bool) -> Self {
        LiveTrack { live, base: None, head: Default::default(), plain }
    }
}

impl RecTrack {
    /// `each` is the channels that also get a track of their own: (channel id, name).
    pub fn new(path: PathBuf, shape: Shape, asc: &[u8], each: Vec<(String, String)>) -> std::io::Result<Self> {
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        let f = BufWriter::with_capacity(1 << 20, File::create(&path)?);
        let (ids, names): (Vec<_>, Vec<_>) = each.into_iter().unzip();
        Ok(RecTrack { each: ids.into_iter().map(|i| (i, 0)).collect(), mp4: Some(Mp4::new(f, shape.w, shape.h, asc.to_vec()).with_tracks(names)), path, base: None, last: 0, audio_pos: 0, paused: false, resume: false, error: None })
    }
    /// Channels recorded on their own.
    pub fn split(&self) -> Vec<String> {
        self.each.iter().map(|e| e.0.clone()).collect()
    }
    pub fn pause(&mut self, on: bool) {
        self.paused = on;
        self.resume |= !on;
    }
    /// How far into the file this moment is, in microseconds. While paused, that's where it will carry on.
    pub fn at(&self, us: u64) -> u64 {
        if self.paused || self.resume { self.last } else { self.base.map_or(0, |b| us.saturating_sub(b)) }
    }
    pub fn finish(&mut self) -> std::io::Result<u64> {
        self.mp4.take().map_or(Ok(0), |m| m.finish())
    }
}

impl Track {
    pub fn busy(&self) -> bool {
        self.live.is_some() || self.rec.is_some() || self.keep
    }

    /// Someone is waiting for a keyframe before they can start.
    pub fn hungry(&self) -> bool {
        self.live.as_ref().is_some_and(|l| l.base.is_none()) || self.rec.as_ref().is_some_and(|r| !r.paused && (r.base.is_none() || r.resume))
    }

    /// Can the format change right now? Not in the middle of a stream or a file.
    pub fn settled(&self) -> bool {
        self.live.as_ref().is_none_or(|l| l.base.is_none()) && self.rec.as_ref().is_none_or(|r| r.base.is_none())
    }
    pub fn plain(&self) -> bool {
        self.live.as_ref().is_some_and(|l| l.plain)
    }

    pub fn video(&mut self, us: u64, f: &Frame, codec: Codec, shape: Shape, asc: &[u8]) {
        let head = f.config.as_ref();
        self.size = (shape.w, shape.h);
        // One copy of the picture serves the stream, the clip buffer and the recording.
        let tag = flv::video_frame(codec, &f.data, f.key, f.cts / 1000);
        let body = tag.slice(flv::head_len(codec)..);
        self.ring.video(us, f.cts, f.key, body.clone(), head);
        if let Some(l) = self.live.as_mut().filter(|l| !l.plain || codec == Codec::H264) {
            if l.base.is_none() && f.key && head.is_some() {
                l.base = Some(us);
                l.live.packet(Kind::Data, 0, flv::metadata(codec, shape.w, shape.h, shape.fps, shape.kbps, AUDIO_KBPS));
                l.live.packet(Kind::Audio, 0, flv::aac_header(asc));
            }
            if let Some(b) = l.base {
                let ts = (us.saturating_sub(b) / 1000) as u32;
                if let Some(h) = head {
                    if *h != l.head {
                        l.live.packet(Kind::Video, ts, flv::video_header(h));
                        l.head = h.clone();
                    }
                }
                l.live.packet(Kind::Video, ts, tag);
            }
        }
        let Some(r) = &mut self.rec else { return };
        if r.paused || r.error.is_some() {
            return;
        }
        if r.base.is_none() || r.resume {
            let (true, Some(_)) = (f.key, head) else { return };
            // after a pause, carry on right where the file left off
            let at = if r.base.is_some() { r.last + 1_000_000 / shape.fps as u64 } else { 0 };
            r.base = Some(us.saturating_sub(at));
            r.resume = false;
        }
        let ts = us.saturating_sub(r.base.unwrap());
        r.last = ts;
        if let Some(m) = &mut r.mp4 {
            if let Err(e) = m.video(ts, f.cts, f.key, body, head) {
                r.error = Some(e.to_string());
            }
        }
    }

    /// `vod` is the same moment without the sounds left out of the Twitch VOD.
    pub fn live_audio(&mut self, us: u64, aac: &[u8], vod: Option<&[u8]>) {
        if let Some((l, b)) = self.live.as_ref().and_then(|l| l.base.map(|b| (l, b))) {
            if us >= b {
                l.live.sound(((us - b) / 1000) as u32, flv::aac_frame(aac), vod.map(|v| v.to_vec().into()));
            }
        }
    }

    pub fn rec_audio(&mut self, us: u64, aac: &[u8]) {
        let aac = bytes::Bytes::copy_from_slice(aac);
        self.ring.sound(us, aac.clone());
        let Some(r) = &mut self.rec else { return };
        let (false, false, Some(b), Some(m)) = (r.paused, r.resume, r.base, &mut r.mp4) else { return };
        if us < b {
            return;
        }
        m.audio(step(&mut r.audio_pos, us - b), aac);
    }

    /// One channel by itself, for recordings with separate sounds.
    pub fn rec_each(&mut self, id: &str, us: u64, aac: &[u8]) {
        let Some(r) = &mut self.rec else { return };
        let (false, false, Some(b), Some(m)) = (r.paused, r.resume, r.base, &mut r.mp4) else { return };
        let Some(i) = r.each.iter().position(|e| e.0 == id).filter(|_| us >= b) else { return };
        m.audio_on(i + 1, step(&mut r.each[i].1, us - b), bytes::Bytes::copy_from_slice(aac));
    }
}

/// Where the next sound frame goes. Frames follow each other exactly; only the first one, or a
/// real gap (over 100 ms), sets the position from the clock.
fn step(pos: &mut u64, us: u64) -> u64 {
    let want = us * 48 / 1000;
    if *pos == 0 || want > *pos + 4800 {
        *pos = want.max(*pos);
    }
    *pos += 1024;
    *pos - 1024
}
