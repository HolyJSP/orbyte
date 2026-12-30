//! The clip editor's side in Rust: reads an MP4, hands pieces to the editor's page, and writes the
//! edited clip. The page decodes, reframes and encodes the picture; the sound is done here.
//!
//! Nothing in here runs unless the editor is open.
use crate::aac::{Aac, FRAME, RATE};
use crate::codec::{Codec, Config};
use crate::mp4::{self, be32, bx, full};
use base64::Engine;
use fdk_aac::dec::{Decoder, Transport};
use serde_json::{Value, json};
use std::fs::File;
use std::io::{self, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

// ── Reading ──

/// One picture or piece of sound in the file.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sample {
    pub at: u64,
    pub size: u32,
    /// When it's shown or heard, in its track's own units.
    pub time: i64,
    pub key: bool,
}
#[derive(Clone, Debug, Default)]
struct Track {
    id: u32,
    scale: u32,
    video: bool,
    entry: Option<(Config, u32, u32)>,
    asc: Vec<u8>,
    samples: Vec<Sample>,
    /// Defaults for fragments: how long, how big, flags.
    each: (u32, u32, u32),
    next: u64,
    shift: i64,
}
#[derive(Clone, Debug, Default)]
pub struct Clip {
    pub config: Config,
    pub size: (u32, u32),
    pub scale: u32,
    pub video: Vec<Sample>,
    pub asc: Vec<u8>,
    pub sound_scale: u32,
    /// The mix. Other sound tracks stay in the original.
    pub sound: Vec<Sample>,
    pub seconds: f64,
}

struct Bytes<'a>(&'a [u8]);
impl<'a> Bytes<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n)?;
        self.0 = b;
        Some(a)
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_be_bytes(self.take(4)?.try_into().ok()?))
    }
    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_be_bytes(self.take(8)?.try_into().ok()?))
    }
}
/// The boxes inside one, as (name, contents).
fn boxes(mut b: &[u8]) -> Vec<(&[u8], &[u8])> {
    let mut o = vec![];
    while b.len() >= 8 {
        let n = u32::from_be_bytes(b[..4].try_into().unwrap()) as usize;
        let n = if n == 0 { b.len() } else { n };
        if n < 8 || n > b.len() {
            break;
        }
        o.push((&b[4..8], &b[8..n]));
        b = &b[n..];
    }
    o
}
fn find<'a>(b: &'a [u8], path: &[&[u8]]) -> Option<&'a [u8]> {
    path.iter().try_fold(b, |b, k| boxes(b).into_iter().find(|x| x.0 == *k).map(|x| x.1))
}

fn track(b: &[u8]) -> Option<Track> {
    let mut t = Track::default();
    let tkhd = find(b, &[b"tkhd"])?;
    t.id = u32::from_be_bytes(tkhd.get(if tkhd[0] == 1 { 20..24 } else { 12..16 })?.try_into().ok()?);
    let mdhd = find(b, &[b"mdia", b"mdhd"])?;
    t.scale = u32::from_be_bytes(mdhd.get(if mdhd[0] == 1 { 20..24 } else { 12..16 })?.try_into().ok()?).max(1);
    let kind = find(b, &[b"mdia", b"hdlr"])?.get(8..12)?;
    t.video = kind == b"vide";
    if !t.video && kind != b"soun" {
        return None;
    }
    let stbl = find(b, &[b"mdia", b"minf", b"stbl"])?;
    let (four, e) = *boxes(find(stbl, &[b"stsd"])?.get(8..)?).first()?;
    if t.video {
        let (w, h) = (u16::from_be_bytes(e.get(24..26)?.try_into().ok()?), u16::from_be_bytes(e.get(26..28)?.try_into().ok()?));
        let inner = boxes(e.get(78..)?);
        let codec = match four {
            b"avc1" | b"avc3" => Codec::H264,
            b"hvc1" | b"hev1" => Codec::Hevc,
            b"av01" => Codec::Av1,
            _ => return None,
        };
        let data = inner.iter().find(|x| matches!(x.0, b"avcC" | b"hvcC" | b"av1C"))?.1.to_vec();
        t.entry = Some((Config { codec, data }, w as u32, h as u32));
    } else if four == b"mp4a" {
        // The description is a few nested tags; the part wanted is tag 5.
        let esds = find(e.get(28..)?, &[b"esds"])?.get(4..)?;
        let mut i = 0;
        while i + 2 < esds.len() {
            let tag = esds[i];
            i += 1;
            let mut len = 0usize;
            while let Some(b) = esds.get(i) {
                i += 1;
                len = len << 7 | (b & 0x7f) as usize;
                if b & 0x80 == 0 {
                    break;
                }
            }
            match tag {
                3 => i += 3,
                4 => i += 13,
                5 => {
                    t.asc = esds.get(i..i + len)?.to_vec();
                    break;
                }
                _ => i += len,
            }
        }
    }
    table(stbl, &mut t);
    // Many files say where playing starts, to skip what the encoder added.
    if let Some(l) = find(b, &[b"edts", b"elst"]) {
        let (long, mut l) = (l[0] == 1, Bytes(l.get(8..)?));
        while !l.0.is_empty() {
            let at = if long { (l.u64()?, l.u64()? as i64).1 } else { (l.u32()?, l.u32()? as i32 as i64).1 };
            l.u32()?;
            if at >= 0 {
                t.shift = at;
                break;
            }
        }
    }
    Some(t)
}

/// An ordinary file keeps one list of everything, spread over several tables.
fn table(stbl: &[u8], t: &mut Track) -> Option<()> {
    let list = |k: &[u8]| -> Option<Vec<u32>> { Some(find(stbl, &[k])?.get(8..)?.chunks_exact(4).map(|c| u32::from_be_bytes(c.try_into().unwrap())).collect()) };
    let sizes = {
        let mut b = Bytes(find(stbl, &[b"stsz"])?.get(4..)?);
        let (one, n) = (b.u32()?, b.u32()? as usize);
        if n > 20_000_000 {
            return None;
        }
        if one > 0 { vec![one; n] } else { (0..n).map_while(|_| b.u32()).collect() }
    };
    if sizes.is_empty() {
        return Some(());
    }
    let chunks: Vec<u64> = match list(b"stco") {
        Some(l) => l.into_iter().map(u64::from).collect(),
        None => find(stbl, &[b"co64"])?.get(8..)?.chunks_exact(8).map(|c| u64::from_be_bytes(c.try_into().unwrap())).collect(),
    };
    let runs = |l: Option<Vec<u32>>| l.into_iter().flat_map(|l| l.chunks_exact(2).map(|c| (c[0], c[1])).collect::<Vec<_>>()).flat_map(|(n, v)| std::iter::repeat_n(v, n.min(20_000_000) as usize));
    let (mut durs, mut late) = (runs(list(b"stts")), runs(list(b"ctts")));
    let keys: Option<std::collections::HashSet<u32>> = list(b"stss").map(|l| l.into_iter().collect());
    let per: Vec<[u32; 2]> = list(b"stsc")?.chunks_exact(3).map(|c| [c[0], c[1]]).collect();
    let (mut n, mut dts, mut p) = (0usize, 0i64, 0usize);
    for (c, at) in chunks.iter().enumerate() {
        while per.get(p + 1).is_some_and(|x| x[0] as usize <= c + 1) {
            p += 1;
        }
        let mut at = *at;
        for _ in 0..per.get(p)?[1] {
            let Some(size) = sizes.get(n) else { break };
            t.samples.push(Sample { at, size: *size, time: dts + late.next().unwrap_or(0) as i32 as i64, key: keys.as_ref().is_none_or(|k| k.contains(&(n as u32 + 1))) });
            at += *size as u64;
            dts += durs.next().unwrap_or(0) as i64;
            n += 1;
        }
    }
    t.next = dts as u64;
    Some(())
}

/// Orbyte's own files come in pieces, each with its own small list.
fn piece(b: &[u8], start: u64, tracks: &mut [Track]) -> Option<()> {
    for (_, traf) in boxes(b).into_iter().filter(|x| x.0 == b"traf") {
        let head = find(traf, &[b"tfhd"])?;
        let flags = u32::from_be_bytes(head.get(..4)?.try_into().ok()?);
        let mut h = Bytes(head.get(4..)?);
        let id = h.u32()?;
        let Some(t) = tracks.iter_mut().find(|t| t.id == id) else { continue };
        let base = if flags & 1 > 0 { h.u64()? } else { start };
        if flags & 2 > 0 {
            h.u32()?;
        }
        let mut each = t.each;
        for (bit, v) in [(8, &mut each.0), (16, &mut each.1), (32, &mut each.2)] {
            if flags & bit > 0 {
                *v = h.u32()?;
            }
        }
        if let Some(d) = find(traf, &[b"tfdt"]) {
            t.next = if d[0] == 1 { Bytes(d.get(4..)?).u64()? } else { Bytes(d.get(4..)?).u32()? as u64 };
        }
        let mut at = base;
        for (_, run) in boxes(traf).into_iter().filter(|x| x.0 == b"trun") {
            let f = u32::from_be_bytes(run.get(..4)?.try_into().ok()?);
            let mut r = Bytes(run.get(4..)?);
            let n = r.u32()?;
            if f & 1 > 0 {
                at = base.checked_add_signed(r.u32()? as i32 as i64)?;
            }
            let first = if f & 4 > 0 { Some(r.u32()?) } else { None };
            for i in 0..n {
                let dur = if f & 0x100 > 0 { r.u32()? } else { each.0 };
                let size = if f & 0x200 > 0 { r.u32()? } else { each.1 };
                let fl = if f & 0x400 > 0 { r.u32()? } else { first.filter(|_| i == 0).unwrap_or(each.2) };
                let late = if f & 0x800 > 0 { r.u32()? as i32 } else { 0 };
                t.samples.push(Sample { at, size, time: t.next as i64 + late as i64, key: fl & 0x1_0000 == 0 });
                at += size as u64;
                t.next += dur as u64;
            }
        }
    }
    Some(())
}

impl Clip {
    pub fn open(p: &Path) -> Result<Clip, String> {
        let mut f = File::open(p).map_err(|_| "That clip isn't there anymore".to_string())?;
        Clip::read(&mut f).ok().flatten().ok_or("Orbyte can't read that file".into())
    }
    fn read<R: Read + Seek>(f: &mut R) -> io::Result<Option<Clip>> {
        let end = f.seek(SeekFrom::End(0))?;
        let (mut at, mut tracks) = (0u64, Vec::<Track>::new());
        while at + 8 <= end {
            f.seek(SeekFrom::Start(at))?;
            let mut h = [0u8; 16];
            f.read_exact(&mut h[..8])?;
            let (mut n, mut head) = (u32::from_be_bytes(h[..4].try_into().unwrap()) as u64, 8);
            if n == 1 {
                f.read_exact(&mut h[8..])?;
                (n, head) = (u64::from_be_bytes(h[8..].try_into().unwrap()), 16);
            } else if n == 0 {
                n = end - at;
            }
            // A file that was cut short is fine up to there.
            if n < head || at + n > end {
                break;
            }
            let kind: [u8; 4] = h[4..8].try_into().unwrap();
            if (&kind == b"moov" || &kind == b"moof") && n < 256 << 20 {
                let mut b = vec![0; (n - head) as usize];
                f.read_exact(&mut b)?;
                if &kind == b"moov" {
                    tracks = boxes(&b).into_iter().filter(|x| x.0 == b"trak").filter_map(|x| track(x.1)).collect();
                    for (_, x) in find(&b, &[b"mvex"]).map(boxes).unwrap_or_default().into_iter().filter(|x| x.0 == b"trex") {
                        let v: Vec<u32> = x.chunks_exact(4).map(|c| u32::from_be_bytes(c.try_into().unwrap())).collect();
                        if let (true, Some(t)) = (v.len() >= 6, tracks.iter_mut().find(|t| Some(&t.id) == v.get(1))) {
                            t.each = (v[3], v[4], v[5]);
                        }
                    }
                } else {
                    piece(&b, at, &mut tracks);
                }
            }
            at += n;
        }
        for t in &mut tracks {
            t.samples.iter_mut().for_each(|s| s.time -= t.shift);
        }
        let Some(v) = tracks.iter().find(|t| t.video && t.entry.is_some() && !t.samples.is_empty()) else { return Ok(None) };
        let (config, w, h) = v.entry.clone().unwrap();
        let s = tracks.iter().find(|t| !t.video && !t.asc.is_empty() && !t.samples.is_empty());
        // The last picture stays up as long as the one before it.
        let mut shown: Vec<i64> = v.samples.iter().map(|s| s.time).collect();
        shown.sort_unstable();
        let last = shown[shown.len() - 1] + if shown.len() > 1 { shown[shown.len() - 1] - shown[shown.len() - 2] } else { v.scale as i64 / 60 };
        Ok(Some(Clip {
            config,
            size: (w, h),
            scale: v.scale,
            seconds: last as f64 / v.scale as f64,
            video: v.samples.clone(),
            asc: s.map(|s| s.asc.clone()).unwrap_or_default(),
            sound_scale: s.map_or(RATE, |s| s.scale),
            sound: s.map(|s| s.samples.clone()).unwrap_or_default(),
        }))
    }
    /// The name browsers know the format by, such as avc1.64002a.
    pub fn codec_name(&self) -> String {
        let d = &self.config.data;
        let b = |i: usize| d.get(i).copied().unwrap_or(0);
        match self.config.codec {
            Codec::H264 => format!("avc1.{:02x}{:02x}{:02x}", b(1), b(2), b(3)),
            Codec::Hevc => {
                let flags = u32::from_be_bytes([b(2), b(3), b(4), b(5)]).reverse_bits();
                let tail: Vec<u8> = (6..12).map(b).collect();
                let keep = tail.iter().rposition(|x| *x != 0).map_or(0, |i| i + 1);
                let tail: String = tail[..keep].iter().map(|x| format!(".{x:X}")).collect();
                format!("hvc1.{}{}.{flags:X}.{}{}{tail}", ["", "A", "B", "C"][(b(1) >> 6) as usize], b(1) & 31, if b(1) & 32 > 0 { "H" } else { "L" }, b(12))
            }
            Codec::Av1 => format!("av01.{}.{:02}{}.{:02}", b(1) >> 5, b(1) & 31, if b(2) & 0x80 > 0 { "H" } else { "M" }, if b(2) & 0x40 > 0 { 10 } else { 8 }),
        }
    }
    fn about(&self) -> Value {
        let us = |t: i64| t * 1_000_000 / self.scale as i64;
        json!({ "codec": self.codec_name(), "config": base64::prelude::BASE64_STANDARD.encode(&self.config.data), "w": self.size.0, "h": self.size.1, "secs": self.seconds, "sound": !self.sound.is_empty(),
            "samples": self.video.iter().map(|s| json!([s.at, s.size, us(s.time).max(0), s.key as u8])).collect::<Vec<_>>() })
    }

    /// The sound from one moment to another, as stereo at 48 kHz. Gaps are silent.
    pub fn pcm(&self, f: &mut File, from: f64, to: f64) -> io::Result<Vec<f32>> {
        let (a, b) = ((from * RATE as f64).round() as i64, (to * RATE as f64).round() as i64);
        let mut out = vec![0f32; (b - a).max(0) as usize * 2];
        let pos = |s: &Sample| s.time * RATE as i64 / self.sound_scale as i64;
        let mut d = Decoder::new(Transport::Raw);
        if self.asc.is_empty() || d.config_raw(&self.asc).is_err() {
            return Ok(out);
        }
        let (mut raw, mut b16) = (vec![], [0i16; 2048 * 8]);
        // Each piece needs the one before it to sound right, so start a little early.
        for s in self.sound.iter().skip_while(|s| pos(s) + 4096 < a).take_while(|s| pos(s) < b + 8192) {
            raw.resize(s.size as usize, 0);
            f.seek(SeekFrom::Start(s.at))?;
            f.read_exact(&mut raw)?;
            if d.fill(&raw).is_err() || d.decode_frame(&mut b16).is_err() {
                continue;
            }
            let info = d.stream_info();
            let (ch, n) = (info.numChannels.max(1) as usize, info.frameSize.max(0) as usize);
            if info.sampleRate != RATE as i32 {
                return Ok(out);
            }
            // The decoder holds back a little, so what comes out belongs earlier.
            let p = pos(s) - a - info.outputDelay as i64;
            for i in 0..n {
                let at = p + i as i64;
                if at >= 0 && (at as usize * 2 + 1) < out.len() {
                    for k in 0..2 {
                        out[at as usize * 2 + k] = b16[i * ch + k.min(ch - 1)] as f32 / 32768.0;
                    }
                }
            }
        }
        Ok(out)
    }
}

/// Loudness over the whole clip in `n` steps, 0 to 1, for the picture of the sound.
pub fn wave(pcm: &[f32], n: usize) -> Vec<f32> {
    let each = pcm.len().div_ceil(n.max(1)).max(1);
    pcm.chunks(each).map(|c| (c.iter().fold(0f32, |a, s| a.max(s.abs())) * 1000.0).round() / 1000.0).collect()
}

/// Makes the new clip's sound. The first frame starts exactly where the picture does, so the file
/// needs no corrections that some sites ignore.
pub fn encode(pcm: &[f32], gain: f32, kbps: u32) -> Result<(Vec<u8>, Vec<Vec<u8>>), String> {
    let mut enc = Aac::new(kbps)?;
    let (asc, delay) = (enc.asc.clone(), enc.delay as usize);
    let skip = delay.div_ceil(FRAME);
    let n = pcm.len() / 2;
    let ramp = (RATE as usize / 125).min(n / 2).max(1); // 8 ms, so a cut doesn't click
    let mut all = vec![0f32; (skip * FRAME - delay) * 2];
    all.extend(pcm.chunks_exact(2).enumerate().flat_map(|(i, s)| {
        let g = gain * (i.min(n - 1 - i) as f32 / ramp as f32).min(1.0);
        [s[0] * g, s[1] * g]
    }));
    let frames = n.div_ceil(FRAME);
    all.resize((skip + frames + 2) * FRAME * 2, 0.0);
    Ok((asc, enc.push(&all).into_iter().skip(skip).take(frames).collect()))
}

// ── Writing ──

/// An ordinary MP4 with its list first, which every site and app accepts.
pub struct Plain {
    path: PathBuf,
    part: PathBuf,
    w: BufWriter<File>,
    size: (u32, u32),
    config: Config,
    asc: Vec<u8>,
    /// Sound still to be written, and the size of each piece that is.
    sound: std::vec::IntoIter<Vec<u8>>,
    heard: Vec<u32>,
    /// (size, time in 90 kHz, keyframe)
    video: Vec<(u32, u64, bool)>,
    /// Each run in the file: is it video, how many samples, where it starts.
    runs: Vec<(bool, u32, u64)>,
    at: u64,
    /// Primaries, transfer, matrix and range, as the encoder says it made them.
    pub color: (u8, u8, u8, bool),
}
const SCALE: u64 = 90_000;

impl Plain {
    pub fn new(path: &Path, size: (u32, u32), config: Config, asc: Vec<u8>, sound: Vec<Vec<u8>>) -> io::Result<Plain> {
        let part = path.with_extension("part");
        Ok(Plain { path: path.into(), w: BufWriter::new(File::create(&part)?), part, size, config, asc, sound: sound.into_iter(), heard: vec![], video: vec![], runs: vec![], at: 0, color: (1, 1, 1, false) })
    }
    fn add(&mut self, video: bool, d: &[u8]) -> io::Result<()> {
        match self.runs.last_mut() {
            Some(r) if r.0 == video => r.1 += 1,
            _ => self.runs.push((video, 1, self.at)),
        }
        self.at += d.len() as u64;
        self.w.write_all(d)
    }
    fn sound_until(&mut self, us: u64) -> io::Result<()> {
        while (self.heard.len() * FRAME) as u64 * 1000 / 48 < us {
            let Some(d) = self.sound.next() else { break };
            self.add(false, &d)?;
            self.heard.push(d.len() as u32);
        }
        Ok(())
    }
    /// Pictures come in the order they're shown.
    pub fn picture(&mut self, us: u64, key: bool, d: &[u8]) -> io::Result<()> {
        let t = us * SCALE / 1_000_000;
        if self.video.is_empty() && !key || self.video.last().is_some_and(|l| t <= l.1) {
            return Err(io::Error::other("Pictures came in the wrong order"));
        }
        // Half a second of each at a time, so players needn't jump around.
        if self.video.len() % 30 == 0 {
            self.sound_until(us)?;
        }
        self.video.push((d.len() as u32, t, key));
        self.add(true, d)
    }
    pub fn finish(mut self, us: u64) -> io::Result<PathBuf> {
        self.sound_until(u64::MAX)?;
        self.w.flush()?;
        let end = (us * SCALE / 1_000_000).max(self.video.last().map_or(0, |v| v.1 + 1));
        if self.video.is_empty() || self.at > 3 << 30 {
            let _ = std::fs::remove_file(&self.part);
            return Err(io::Error::other(if self.video.is_empty() { "There were no pictures" } else { "That's too long for one clip" }));
        }
        let ftyp = bx(b"ftyp", b"isom\0\0\x02\0isomiso2mp41");
        // The list's own size decides where everything after it starts, and doesn't depend on that.
        let base = (ftyp.len() + self.moov(end, 0).len() + 8) as u64;
        let moov = self.moov(end, base);
        let mut out = BufWriter::new(File::create(&self.path)?);
        out.write_all(&ftyp)?;
        out.write_all(&moov)?;
        out.write_all(&(self.at as u32 + 8).to_be_bytes())?;
        out.write_all(b"mdat")?;
        io::copy(&mut File::open(&self.part)?, &mut out)?;
        out.flush()?;
        let _ = std::fs::remove_file(&self.part);
        Ok(self.path.clone())
    }
    fn moov(&self, end: u64, base: u64) -> Vec<u8> {
        let ms = |t: u64, scale: u64| (t * 1000 / scale) as u32;
        // Samples in a row that last equally long share a line.
        let mut times: Vec<(u32, u32)> = vec![];
        for (i, v) in self.video.iter().enumerate() {
            let d = (self.video.get(i + 1).map_or(end, |n| n.1) - v.1) as u32;
            match times.last_mut() {
                Some(l) if l.1 == d => l.0 += 1,
                _ => times.push((1, d)),
            }
        }
        let stbl = |entry: Vec<u8>, times: &[(u32, u32)], sizes: Vec<u32>, video: bool| {
            let list = |k: &[u8; 4], n: usize, body: Vec<u32>| full(k, 0, 0, &[be32(&[n as u32]), be32(&body)].concat());
            let runs: Vec<&(bool, u32, u64)> = self.runs.iter().filter(|r| r.0 == video).collect();
            let mut b = full(b"stsd", 0, 0, &[be32(&[1]), entry].concat());
            b.extend(list(b"stts", times.len(), times.iter().flat_map(|t| [t.0, t.1]).collect()));
            if video {
                let keys: Vec<u32> = self.video.iter().enumerate().filter(|v| v.1.2).map(|v| v.0 as u32 + 1).collect();
                b.extend(list(b"stss", keys.len(), keys));
            }
            b.extend(list(b"stsc", runs.len(), runs.iter().enumerate().flat_map(|(i, r)| [i as u32 + 1, r.1, 1]).collect()));
            b.extend(full(b"stsz", 0, 0, &[be32(&[0, sizes.len() as u32]), be32(&sizes)].concat()));
            b.extend(list(b"stco", runs.len(), runs.iter().map(|r| (base + r.2) as u32).collect()));
            b
        };
        let (w, h) = (self.size.0 as u16, self.size.1 as u16);
        let v = mp4::trak(1, SCALE as u32, b"vide", &full(b"vmhd", 0, 1, &[0; 8]), &stbl(mp4::picture(&self.config, w, h, self.color), &times, self.video.iter().map(|v| v.0).collect(), true), w, h, "Orbyte", true, (ms(end, SCALE), end as u32));
        let mut tracks = vec![v];
        let n = self.heard.len() as u32;
        if n > 0 {
            let len = n * FRAME as u32;
            tracks.push(mp4::trak(2, RATE, b"soun", &full(b"smhd", 0, 0, &[0; 4]), &stbl(mp4::sound(&self.asc), &[(n, FRAME as u32)], self.heard.clone(), false), 0, 0, "Orbyte", true, (ms(len as u64, RATE as u64), len)));
        }
        bx(b"moov", &[mp4::mvhd(ms(end, SCALE), tracks.len() as u32 + 1), tracks.concat()].concat())
    }
    /// Stops, leaving nothing behind.
    pub fn cancel(self) {
        let part = self.part.clone();
        drop(self);
        let _ = std::fs::remove_file(part);
    }
}

// ── What the editor's page asks for ──

pub struct Answer {
    pub code: u16,
    pub kind: &'static str,
    /// For a part of a file: first byte, last byte and the whole length.
    pub range: Option<(u64, u64, u64)>,
    pub body: Vec<u8>,
}
/// The most that's read into memory for one answer.
const MOST: u64 = 4 << 20;

/// Serves the clips in one folder and writes edited ones back. It can't reach any other file.
pub struct Desk {
    dir: PathBuf,
    open: Option<(String, Clip)>,
    saving: Option<(String, Plain, f64)>,
}
/// Text that's allowed in a file name.
fn tidy(s: &str) -> String {
    let s: String = s.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { ' ' } else { c }).take(100).collect();
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
/// What a new clip is called: the date and the game, like "12-29-2026-Counter-Strike 2.mp4". The next ones that
/// day get (2), (3) and so on. `when` is year, month and day.
pub fn title(when: (u16, u16, u16), game: &str, replay: bool, dir: &Path) -> String {
    let (game, (y, m, d)) = (tidy(game), when);
    let game = game.trim_matches(['.', ' ']);
    let s = format!("{m:02}-{d:02}-{y:04}-{}{}", if game.is_empty() { "Clip" } else { game }, if replay { " replay" } else { "" });
    (1..).map(|n| if n == 1 { s.clone() } else { format!("{s} ({n})") }).find(|n| !["", " vertical"].iter().any(|v| dir.join(format!("{n}{v}.mp4")).exists())).unwrap() + ".mp4"
}

impl Desk {
    pub fn new(dir: PathBuf) -> Desk {
        // Left over from a save that was cut off.
        for f in std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|f| f.path()) {
            if f.extension().is_some_and(|e| e == "part") {
                let _ = std::fs::remove_file(f);
            }
        }
        Desk { dir, open: None, saving: None }
    }
    /// A clip in the folder, by its plain name.
    pub fn file(&self, name: &str) -> Result<PathBuf, String> {
        let p = Path::new(name);
        let plain = p.file_name().is_some_and(|f| f == p.as_os_str()) && !name.contains(['/', '\\', ':']);
        if !plain || !name.to_lowercase().ends_with(".mp4") {
            return Err("That isn't a clip".into());
        }
        let p = self.dir.join(name);
        if p.is_file() { Ok(p) } else { Err("That clip isn't there anymore".into()) }
    }
    /// A free file name close to the one asked for.
    fn free(&self, want: &str) -> String {
        let s = tidy(want.trim_end_matches(".mp4"));
        let s = s.trim_matches(['.', ' ']);
        // Names Windows keeps for devices.
        let taken = ["con", "prn", "aux", "nul"].contains(&s.to_lowercase().as_str()) || (s.len() == 4 && ["com", "lpt"].contains(&s[..s.len().min(3)].to_lowercase().as_str()));
        let s = if s.is_empty() || taken { "Clip edit" } else { s };
        (1..).map(|n| if n == 1 { format!("{s}.mp4") } else { format!("{s} {n}.mp4") }).find(|n| !self.dir.join(n).exists() && !self.dir.join(n).with_extension("part").exists()).unwrap()
    }
    fn clip(&mut self, name: &str) -> Result<&Clip, String> {
        let p = self.file(name)?;
        if self.open.as_ref().is_none_or(|o| o.0 != name) {
            self.open = Some((name.into(), Clip::open(&p)?));
        }
        Ok(&self.open.as_ref().unwrap().1)
    }
    /// `path` is everything after the address, `range` the browser's Range header.
    pub fn ask(&mut self, path: &str, range: Option<&str>, body: &[u8]) -> Answer {
        self.answer(path, range, body).unwrap_or_else(|m| Answer { code: 400, kind: "text/plain; charset=utf-8", range: None, body: m.into_bytes() })
    }
    fn answer(&mut self, path: &str, range: Option<&str>, body: &[u8]) -> Result<Answer, String> {
        let name = |k: &str| -> Option<String> { path.strip_prefix(k).map(plain) };
        let ok = |v: Value| Ok(Answer { code: 200, kind: "application/json", range: None, body: v.to_string().into_bytes() });
        let bad = |e: io::Error| match e.kind() {
            io::ErrorKind::StorageFull => "Your disk is full".to_string(),
            _ => format!("Couldn't save the clip: {e}"),
        };
        if path == "list" {
            let mut l: Vec<(u64, String, u64)> = std::fs::read_dir(&self.dir)
                .into_iter()
                .flatten()
                .flatten()
                .filter_map(|f| {
                    let (n, m) = (f.file_name().to_str()?.to_string(), f.metadata().ok()?);
                    let at = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_millis() as u64;
                    (m.is_file() && n.to_lowercase().ends_with(".mp4")).then_some((at, n, m.len()))
                })
                .collect();
            l.sort_by(|a, b| b.cmp(a));
            return ok(json!(l.into_iter().take(500).map(|(at, n, size)| json!({ "name": n, "at": at, "size": size })).collect::<Vec<_>>()));
        }
        if let Some(n) = name("info/") {
            self.open = None; // it may have changed
            let v = self.clip(&n)?.about();
            return ok(v);
        }
        if let Some(n) = name("wave/") {
            let p = self.file(&n)?;
            let c = self.clip(&n)?;
            // Long recordings would take a while, and only clips need this.
            if c.seconds > 900.0 {
                return ok(json!([]));
            }
            let mut f = File::open(p).map_err(|e| e.to_string())?;
            let pcm = c.pcm(&mut f, 0.0, c.seconds).map_err(|e| e.to_string())?;
            return ok(json!(wave(&pcm, 400)));
        }
        if let Some(n) = name("clip/") {
            let mut f = File::open(self.file(&n)?).map_err(|e| e.to_string())?;
            let len = f.metadata().map_err(|e| e.to_string())?.len();
            let (a, b) = part(range, len).ok_or("Bad range")?;
            let mut d = vec![0; (b - a + 1) as usize];
            f.seek(SeekFrom::Start(a)).and_then(|_| f.read_exact(&mut d)).map_err(|e| e.to_string())?;
            return Ok(Answer { code: 206, kind: "video/mp4", range: Some((a, b, len)), body: d });
        }
        match path {
            "start" => {
                let v: Value = serde_json::from_slice(body).map_err(|e| e.to_string())?;
                let n = |k: &str| v[k].as_f64().unwrap_or(0.0);
                let src = v["clip"].as_str().unwrap_or("").to_string();
                let p = self.file(&src)?;
                let c = self.clip(&src)?;
                let (from, to) = (n("from").max(0.0), n("to").min(c.seconds + 1.0));
                if to - from < 0.1 || to - from > 1800.0 {
                    return Err("Pick between a moment and 30 minutes".into());
                }
                let (w, h) = (n("w") as u32, n("h") as u32);
                if !(16..=8192).contains(&w) || !(16..=8192).contains(&h) {
                    return Err("That size doesn't work".into());
                }
                let data = base64::prelude::BASE64_STANDARD.decode(v["config"].as_str().unwrap_or("")).map_err(|e| e.to_string())?;
                let config = Config { codec: Codec::named(v["codec"].as_str().unwrap_or("")), data };
                let gain = n("gain").clamp(0.0, 4.0) as f32;
                let (asc, sound) = if gain > 0.0 && !c.sound.is_empty() {
                    let mut f = File::open(p).map_err(|e| e.to_string())?;
                    let pcm = c.pcm(&mut f, from, to).map_err(|e| e.to_string())?;
                    encode(&pcm, gain, 192)?
                } else {
                    (vec![], vec![])
                };
                let out = self.free(v["name"].as_str().unwrap_or(""));
                if let Some(s) = self.saving.take() {
                    s.1.cancel();
                }
                let mut file = Plain::new(&self.dir.join(&out), (w, h), config, asc, sound).map_err(bad)?;
                let color = |k: &str| match v[k].as_str().unwrap_or("") {
                    "bt470bg" => 5,
                    "smpte170m" => 6,
                    "iec61966-2-1" => 13,
                    _ => 1,
                };
                file.color = (color("primaries"), color("transfer"), color("matrix"), v["full"] == true);
                self.saving = Some((out.clone(), file, to - from));
                ok(json!({ "name": out }))
            }
            // Several pictures at once: how many bytes, is it a keyframe, when (microseconds), then the bytes.
            "put" => {
                let s = self.saving.as_mut().ok_or("Nothing is being saved")?;
                let mut b = body;
                while b.len() >= 13 {
                    let (h, rest) = b.split_at(13);
                    let n = u32::from_le_bytes(h[..4].try_into().unwrap()) as usize;
                    let us = u64::from_le_bytes(h[5..13].try_into().unwrap());
                    let (d, rest) = rest.split_at_checked(n).ok_or("A piece went missing")?;
                    s.1.picture(us, h[4] == 1, d).map_err(bad)?;
                    b = rest;
                }
                ok(json!({}))
            }
            "finish" => {
                let (name, w, secs) = self.saving.take().ok_or("Nothing is being saved")?;
                w.finish((secs * 1e6) as u64).map_err(bad)?;
                ok(json!({ "name": name }))
            }
            "cancel" => {
                if let Some(s) = self.saving.take() {
                    s.1.cancel();
                }
                ok(json!({}))
            }
            _ => Ok(Answer { code: 404, kind: "text/plain", range: None, body: vec![] }),
        }
    }
}
impl Drop for Desk {
    /// Closing the window in the middle of a save leaves no half file.
    fn drop(&mut self) {
        if let Some(s) = self.saving.take() {
            s.1.cancel();
        }
    }
}
/// Undoes a web address's %20 and friends.
fn plain(s: &str) -> String {
    url::form_urlencoded::parse(format!("a={}", s.replace('+', "%2B")).as_bytes()).next().map(|x| x.1.into_owned()).unwrap_or_default()
}
/// The first and last byte wanted, never more than a few megabytes at once.
fn part(range: Option<&str>, len: u64) -> Option<(u64, u64)> {
    let r = range.and_then(|r| r.trim().strip_prefix("bytes=")).unwrap_or("0-");
    let (a, b) = r.split(',').next()?.split_once('-')?;
    let (a, b) = if a.is_empty() { (len.checked_sub(b.parse::<u64>().ok()?.min(len))?, len.checked_sub(1)?) } else { (a.parse().ok()?, b.parse().unwrap_or(u64::MAX).min(len.checked_sub(1)?)) };
    (a <= b).then_some((a, b.min(a + MOST - 1)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn dir(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("orbyte-clip-{n}-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&d);
        d
    }
    /// A test video whose sound is silent except for a tone from 2.0 to 2.5 seconds.
    fn make(p: &Path, more: &[&str]) {
        let ok = Command::new("ffmpeg")
            .args(["-y", "-v", "error", "-f", "lavfi", "-i", "testsrc2=size=640x360:rate=30:duration=5", "-f", "lavfi", "-i", "aevalsrc='if(between(t,2,2.5),0.5*sin(2*PI*880*t),0)':s=48000:d=5", "-c:v", "libx264", "-g", "30", "-pix_fmt", "yuv420p", "-c:a", "aac", "-ac", "2"])
            .args(more)
            .arg(p)
            .status()
            .unwrap();
        assert!(ok.success());
    }
    fn probe(p: &Path, what: &str) -> String {
        let o = Command::new("ffprobe").args(["-v", "error", "-show_entries", what, "-of", "csv=p=0"]).arg(p).output().unwrap();
        assert!(o.stderr.is_empty(), "{}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8(o.stdout).unwrap()
    }
    /// The first moment that isn't silent, in seconds.
    fn loud_at(pcm: &[f32]) -> f64 {
        pcm.chunks_exact(2).position(|s| s[0].abs() > 0.1).unwrap() as f64 / RATE as f64
    }

    #[test]
    fn clips_are_named_by_date_and_game() {
        let d = std::env::temp_dir().join(format!("orbyte-names-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let t = |g: &str| title((2026, 1, 9), g, false, &d);
        assert_eq!(t("Counter-Strike 2"), "01-09-2026-Counter-Strike 2.mp4");
        std::fs::write(d.join(t("Counter-Strike 2")), "").unwrap();
        assert_eq!(t("Counter-Strike 2"), "01-09-2026-Counter-Strike 2 (2).mp4");
        std::fs::write(d.join("01-09-2026-Counter-Strike 2 (2) vertical.mp4"), "").unwrap();
        assert_eq!(t("Counter-Strike 2"), "01-09-2026-Counter-Strike 2 (3).mp4");
        assert_eq!((t("  "), t("Call of Duty: Warzone"), t("What?/..")), ("01-09-2026-Clip.mp4".into(), "01-09-2026-Call of Duty Warzone.mp4".into(), "01-09-2026-What.mp4".into()));
        assert_eq!(title((2026, 12, 29), "VALORANT", true, &d), "12-29-2026-VALORANT replay.mp4");
        std::fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn reads_both_kinds_of_file_and_finds_every_picture() {
        let d = dir("read");
        for (n, more) in [("plain.mp4", &["-bf", "2"][..]), ("pieces.mp4", &["-bf", "2", "-movflags", "frag_keyframe+empty_moov+default_base_moof"]), ("late.mp4", &["-bf", "0", "-movflags", "frag_keyframe+empty_moov"])] {
            let p = d.join(n);
            make(&p, more);
            let c = Clip::open(&p).unwrap();
            assert_eq!((c.size, c.video.len(), c.video.iter().filter(|s| s.key).count()), ((640, 360), 150, 5), "{n}");
            assert!((c.seconds - 5.0).abs() < 0.11 && c.codec_name().starts_with("avc1.64"), "{n} {} {}", c.seconds, c.codec_name());
            // The same places in the file as ffprobe finds.
            let want: Vec<(u64, u32)> = probe(&p, "packet=codec_type,size,pos").lines().filter(|l| l.starts_with("video")).map(|l| { let f: Vec<_> = l.split(',').collect(); (f[2].parse().unwrap(), f[1].parse().unwrap()) }).collect();
            assert_eq!(c.video.iter().map(|s| (s.at, s.size)).collect::<Vec<_>>(), want, "{n}");
            let pcm = c.pcm(&mut File::open(&p).unwrap(), 0.0, 5.0).unwrap();
            // Some files start both a little late. What counts is that sound and picture agree. Files in
            // pieces from ffmpeg don't note the 21 ms its encoder adds.
            let first = c.video.iter().map(|s| s.time).min().unwrap() as f64 / c.scale as f64;
            assert!((loud_at(&pcm) - 2.0 - first).abs() < if n == "plain.mp4" { 0.01 } else { 0.022 }, "{n} {} {first}", loud_at(&pcm));
            assert!((loud_at(&c.pcm(&mut File::open(&p).unwrap(), 1.5, 3.0).unwrap()) - 0.5 - first).abs() < 0.022);
        }
        assert!(Clip::open(&d.join("gone.mp4")).is_err());
        std::fs::write(d.join("junk.mp4"), vec![7; 5000]).unwrap();
        assert!(Clip::open(&d.join("junk.mp4")).is_err());
        // Cut short, as after a crash: what's there still opens. Any cut must be safe.
        let all = std::fs::read(d.join("pieces.mp4")).unwrap();
        for n in (0..all.len()).step_by(7919) {
            std::fs::write(d.join("cut.mp4"), &all[..n]).unwrap();
            let _ = Clip::open(&d.join("cut.mp4"));
        }
    }

    #[test]
    fn saves_a_trimmed_clip_other_players_accept() {
        let d = dir("save");
        make(&d.join("My clip.mp4"), &["-bf", "0"]);
        let mut k = Desk::new(d.clone());
        let get = |a: Answer| { assert!(a.code < 300, "{}", String::from_utf8_lossy(&a.body)); serde_json::from_slice::<Value>(&a.body).unwrap() };
        assert_eq!(get(k.ask("list", None, b""))[0]["name"], "My clip.mp4");
        let i = get(k.ask("info/My%20clip.mp4", None, b""));
        // Keyframes are one second apart, so 1 to 3 seconds can be copied as it is.
        let o = get(k.ask("start", None, json!({ "clip": "My clip.mp4", "from": 1.0, "to": 3.0, "w": 640, "h": 360, "codec": "H.264", "config": i["config"], "gain": 1.0, "name": "Best: shot?" }).to_string().as_bytes()));
        assert_eq!(o["name"], "Best shot.mp4");
        let mut b = vec![];
        for s in i["samples"].as_array().unwrap().iter().filter(|s| (1_000_000..2_999_000).contains(&s[2].as_u64().unwrap())) {
            let (at, n) = (s[0].as_u64().unwrap(), s[1].as_u64().unwrap());
            let a = k.ask("clip/My%20clip.mp4", Some(&format!("bytes={at}-{}", at + n - 1)), b"");
            assert_eq!((a.code, a.body.len() as u64), (206, n));
            b.extend((n as u32).to_le_bytes());
            b.push(s[3].as_u64().unwrap() as u8);
            b.extend((s[2].as_u64().unwrap() - 1_000_000).to_le_bytes());
            b.extend(a.body);
        }
        get(k.ask("put", None, &b));
        get(k.ask("finish", None, b""));
        let p = d.join("Best shot.mp4");
        let s = probe(&p, "stream=codec_name,nb_frames,duration,start_time");
        assert!(s.contains("h264,0.000000,2.000000,60") && s.contains("aac,0.000000,2.0"), "{s}");
        // The list comes before the video, and no player has to guess.
        let raw = std::fs::read(&p).unwrap();
        let place = |k: &[u8]| raw.windows(4).position(|w| w == k).unwrap();
        assert!(place(b"moov") < place(b"mdat") && !raw.windows(4).any(|w| w == b"elst"));
        let o = Command::new("ffmpeg").args(["-v", "warning", "-xerror", "-i"]).arg(&p).args(["-f", "null", "-"]).output().unwrap();
        assert!(o.status.success() && o.stderr.is_empty(), "{}", String::from_utf8_lossy(&o.stderr));
        // The tone was at 2.0, so it's at 1.0 now, to within a hundredth.
        let raw = Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(&p).args(["-f", "f32le", "-ac", "2", "-ar", "48000", "-"]).output().unwrap().stdout;
        let pcm: Vec<f32> = raw.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
        assert!((loud_at(&pcm) - 1.0).abs() < 0.01, "{}", loud_at(&pcm));
        // An edited clip can be edited again.
        assert!((Clip::open(&p).unwrap().seconds - 2.0).abs() < 0.01);
        assert_eq!(k.free("Best shot"), "Best shot 2.mp4");
    }

    #[test]
    fn stays_in_its_folder_and_leaves_no_mess() {
        let d = dir("safe");
        make(&d.join("a.mp4"), &["-t", "1"]);
        std::fs::write(d.join("notes.txt"), "x").unwrap();
        let mut k = Desk::new(d.clone());
        for bad in ["clip/..%2Fa.mp4", "clip/notes.txt", "clip/C%3A%5Ca.mp4", "info/", "clip/%2Fetc%2Fpasswd", "wave/no.mp4"] {
            assert_eq!(k.ask(bad, None, b"").code, 400, "{bad}");
        }
        assert_eq!((k.free("../../x"), k.free("con"), k.free("...")), ("x.mp4".into(), "Clip edit.mp4".into(), "Clip edit.mp4".into()));
        assert_eq!((part(None, 10), part(Some("bytes=2-5"), 10), part(Some("bytes=-3"), 10), part(Some("bytes=20-"), 10), part(None, 0)), (Some((0, 9)), Some((2, 5)), Some((7, 9)), None, None));
        assert_eq!(part(Some("bytes=0-"), 1 << 30), Some((0, MOST - 1)));
        let i: Value = serde_json::from_slice(&k.ask("info/a.mp4", None, b"").body).unwrap();
        let go = json!({ "clip": "a.mp4", "from": 0, "to": 1, "w": 640, "h": 360, "codec": "H.264", "config": i["config"], "gain": 0, "name": "b" }).to_string();
        assert_eq!(k.ask("start", None, go.as_bytes()).code, 200);
        assert!(d.join("b.part").exists() && !d.join("b.mp4").exists());
        assert_eq!(k.ask("put", None, &[255; 20]).code, 400);
        assert_eq!(k.ask("finish", None, b"").code, 400); // no pictures came
        assert_eq!(k.ask("start", None, go.as_bytes()).code, 200);
        drop(k);
        let left: Vec<_> = std::fs::read_dir(&d).unwrap().flatten().map(|f| f.file_name()).filter(|n| n != "a.mp4" && n != "notes.txt").collect();
        assert!(left.is_empty(), "{left:?}");
    }
    #[test]
    fn volume_and_edges() {
        let pcm: Vec<f32> = (0..RATE).flat_map(|i| [(i as f32 * 0.1).sin() * 0.4; 2]).collect();
        let (asc, f) = encode(&pcm, 0.5, 192).unwrap();
        assert_eq!(f.len(), 47);
        let mut d = Decoder::new(Transport::Raw);
        d.config_raw(&asc).unwrap();
        let (mut b, mut top) = ([0i16; 4096], 0);
        for x in f {
            d.fill(&x).unwrap();
            if d.decode_frame(&mut b).is_ok() { top = top.max(b.iter().map(|s| s.unsigned_abs()).max().unwrap()) }
        }
        assert!((0.17..0.23).contains(&(top as f32 / 32768.0)), "{top}");
        assert_eq!(wave(&[0.0, 0.5, -0.25, 0.1], 2), [0.5, 0.25]);
    }
}
