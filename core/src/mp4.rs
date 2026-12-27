//! Fragmented MP4 writer. The file is playable up to the last fragment even if the app or PC
//! crashes, because nothing has to be rewritten at the end.
use crate::codec::Config;
use bytes::Bytes;
use std::io::{self, Write};

const AUDIO_SCALE: u32 = 48000;
const VIDEO_SCALE: u32 = 90000;

struct Sample {
    ts: u64,
    data: Bytes,
    key: bool,
    cts: u32,
}

pub struct Mp4<W: Write> {
    w: W,
    width: u16,
    height: u16,
    asc: Vec<u8>,
    started: bool,
    seq: u32,
    video: Vec<Sample>,
    /// The mix first, then one per sound.
    audio: Vec<Vec<Sample>>,
    names: Vec<String>,
    last_video_dur: u64,
    frag_start: u64,
    pub bytes: u64,
}

fn bx(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut v = ((body.len() + 8) as u32).to_be_bytes().to_vec();
    v.extend_from_slice(kind);
    v.extend_from_slice(body);
    v
}
fn full(kind: &[u8; 4], version: u8, flags: u32, body: &[u8]) -> Vec<u8> {
    let mut b = (((version as u32) << 24) | flags).to_be_bytes().to_vec();
    b.extend_from_slice(body);
    bx(kind, &b)
}
fn be32(v: &[u32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_be_bytes()).collect()
}
const MATRIX: [u32; 9] = [0x10000, 0, 0, 0, 0x10000, 0, 0, 0, 0x4000_0000];

impl<W: Write> Mp4<W> {
    pub fn new(w: W, width: u32, height: u32, asc: Vec<u8>) -> Self {
        Mp4 { w, width: width as u16, height: height as u16, asc, started: false, seq: 0, video: vec![], audio: vec![vec![]], names: vec![], last_video_dur: 1500, frag_start: 0, bytes: 0 }
    }

    /// Add a sound track for each name, after the mix. Players use the mix; editors see them all.
    pub fn with_tracks(mut self, names: Vec<String>) -> Self {
        self.audio.extend(names.iter().map(|_| vec![]));
        self.names = names;
        self
    }

    fn put(&mut self, b: &[u8]) -> io::Result<()> {
        self.bytes += b.len() as u64;
        self.w.write_all(b)
    }

    /// `ts` is microseconds since the recording started, and `cts` how much later the picture is
    /// shown. The first frame must be a keyframe.
    pub fn video(&mut self, ts: u64, cts: u32, key: bool, avcc: Bytes, config: Option<&Config>) -> io::Result<()> {
        if !self.started {
            let (true, Some(c)) = (key, config) else { return Ok(()) };
            self.header(c)?;
            self.started = true;
        }
        let t = ts * VIDEO_SCALE as u64 / 1_000_000;
        if key && !self.video.is_empty() && t.saturating_sub(self.frag_start) >= VIDEO_SCALE as u64 {
            self.flush(Some(t))?;
        }
        if self.video.is_empty() {
            self.frag_start = t;
        }
        self.video.push(Sample { ts: t, data: avcc, key, cts: (cts as u64 * VIDEO_SCALE as u64 / 1_000_000) as u32 });
        Ok(())
    }

    /// `pos` is the sample position (48 kHz) of this 1024-sample frame since the recording started.
    pub fn audio(&mut self, pos: u64, raw: Bytes) {
        self.audio_on(0, pos, raw);
    }
    /// Track 0 is the mix, 1 the first name given to `with_tracks`.
    pub fn audio_on(&mut self, track: usize, pos: u64, raw: Bytes) {
        if let (true, Some(t)) = (self.started, self.audio.get_mut(track)) {
            t.push(Sample { ts: pos, data: raw, key: true, cts: 0 });
        }
    }

    pub fn finish(mut self) -> io::Result<u64> {
        self.flush(None)?;
        self.w.flush()?;
        Ok(self.bytes)
    }

    fn header(&mut self, c: &Config) -> io::Result<()> {
        let (w, h) = (self.width, self.height);
        let ftyp = bx(b"ftyp", b"isom\0\0\x02\0isomiso6mp41");
        let mut mvhd = be32(&[0, 0, 1000, 0, 0x10000, 0x0100_0000, 0, 0]);
        mvhd.extend(be32(&MATRIX));
        mvhd.extend(be32(&[0, 0, 0, 0, 0, 0, self.audio.len() as u32 + 2]));

        let mut visual = vec![0; 6];
        visual.extend([0, 1]);
        visual.extend([0; 16]);
        visual.extend(w.to_be_bytes());
        visual.extend(h.to_be_bytes());
        visual.extend(be32(&[0x48_0000, 0x48_0000, 0]));
        visual.extend([0, 1]);
        visual.extend([0; 32]);
        visual.extend([0, 0x18, 0xff, 0xff]);
        visual.extend(bx([b"avcC", b"hvcC", b"av1C"][c.codec as usize], &c.data));
        visual.extend(bx(b"colr", &[&b"nclx"[..], &[0, 1, 0, 1, 0, 1, 0]].concat()));

        let mut sound = vec![0; 6];
        sound.extend([0, 1]);
        sound.extend([0; 8]);
        sound.extend([0, 2, 0, 16, 0, 0, 0, 0]);
        sound.extend((AUDIO_SCALE << 16).to_be_bytes());
        let a = self.asc.len() as u8;
        let mut es = vec![3, 23 + a, 0, 1, 0, 4, 15 + a, 0x40, 0x15];
        es.extend([0; 11]);
        es.extend([5, a]);
        es.extend(&self.asc);
        es.extend([6, 1, 2]);
        sound.extend(full(b"esds", 0, 0, &es));

        let v = trak(1, VIDEO_SCALE, b"vide", &full(b"vmhd", 0, 1, &[0; 8]), &bx(c.codec.four(), &visual), w, h, "Orbyte", true);
        let entry = bx(b"mp4a", &sound);
        let s: Vec<u8> = (0..self.audio.len())
            .flat_map(|i| {
                let name = if i == 0 { if self.names.is_empty() { "Orbyte" } else { "Everything" } } else { &self.names[i - 1] };
                trak(2 + i as u32, AUDIO_SCALE, b"soun", &full(b"smhd", 0, 0, &[0; 4]), &entry, 0, 0, name, i == 0)
            })
            .collect();
        let trex = |id| full(b"trex", 0, 0, &be32(&[id, 1, 0, 0, 0]));
        let mvex = bx(b"mvex", &(1..self.audio.len() as u32 + 2).flat_map(trex).collect::<Vec<u8>>());
        let moov = bx(b"moov", &[full(b"mvhd", 0, 0, &mvhd), v, s, mvex].concat());
        self.put(&ftyp)?;
        self.put(&moov)
    }

    fn flush(&mut self, next_video: Option<u64>) -> io::Result<()> {
        if self.video.is_empty() {
            return Ok(());
        }
        let video = std::mem::take(&mut self.video);
        // keep audio that belongs after this fragment
        let cut = next_video.map(|t| t * AUDIO_SCALE as u64 / VIDEO_SCALE as u64);
        let audio: Vec<Vec<Sample>> = self
            .audio
            .iter_mut()
            .map(|t| {
                let keep = cut.map_or(t.len(), |c| t.partition_point(|s| s.ts < c));
                let rest = t.split_off(keep);
                std::mem::replace(t, rest)
            })
            .collect();

        let mut vt = Vec::new();
        let late = video.iter().any(|s| s.cts > 0);
        for (i, s) in video.iter().enumerate() {
            let next = video.get(i + 1).map(|n| n.ts).or(next_video);
            let dur = next.map_or(self.last_video_dur, |n| n.saturating_sub(s.ts).max(1));
            self.last_video_dur = dur;
            vt.extend(be32(&[dur as u32, s.data.len() as u32, if s.key { 0x0200_0000 } else { 0x0101_0000 }]));
            if late {
                vt.extend(s.cts.to_be_bytes());
            }
        }
        let at: Vec<Vec<u8>> = audio
            .iter()
            .map(|t| t.iter().enumerate().flat_map(|(i, s)| be32(&[t.get(i + 1).map_or(1024, |n| n.ts.saturating_sub(s.ts).max(1)) as u32, s.data.len() as u32])).collect())
            .collect();
        let bytes = |t: &[Sample]| t.iter().map(|s| s.data.len()).sum::<usize>();
        self.seq += 1;
        let traf = |id: u32, base: u64, flags: u32, n: usize, off: u32, entries: &[u8]| {
            let mut trun = be32(&[n as u32, off]);
            trun.extend_from_slice(entries);
            bx(b"traf", &[full(b"tfhd", 0, 0x2_0000, &be32(&[id])), full(b"tfdt", 1, 0, &base.to_be_bytes()), full(b"trun", 0, flags, &trun)].concat())
        };
        let moof = |vo: u32, mut ao: u32| {
            let mut b = full(b"mfhd", 0, 0, &be32(&[self.seq]));
            b.extend(traf(1, video[0].ts, if late { 0xf01 } else { 0x701 }, video.len(), vo, &vt));
            for (i, t) in audio.iter().enumerate() {
                if let Some(a) = t.first() {
                    b.extend(traf(2 + i as u32, a.ts, 0x301, t.len(), ao, &at[i]));
                    ao += bytes(t) as u32;
                }
            }
            bx(b"moof", &b)
        };
        let size = moof(0, 0).len() as u32 + 8;
        let vlen = bytes(&video);
        let alen: usize = audio.iter().map(|t| bytes(t)).sum();
        let mut out = moof(size, size + vlen as u32);
        out.extend(((vlen + alen + 8) as u32).to_be_bytes());
        out.extend(b"mdat");
        for s in video.iter().chain(audio.iter().flatten()) {
            out.extend_from_slice(&s.data);
        }
        self.put(&out)
    }
}

#[allow(clippy::too_many_arguments)]
fn trak(id: u32, scale: u32, handler: &[u8; 4], media_header: &[u8], entry: &[u8], w: u16, h: u16, name: &str, on: bool) -> Vec<u8> {
    let mut tkhd = be32(&[0, 0, id, 0, 0, 0, 0, (w == 0) as u32, if w == 0 { 0x0100_0000 } else { 0 }]);
    tkhd.extend(be32(&MATRIX));
    tkhd.extend(be32(&[(w as u32) << 16, (h as u32) << 16]));
    let mut hdlr = vec![0; 4];
    hdlr.extend(handler);
    hdlr.extend([0; 12]);
    hdlr.extend(name.bytes().filter(|b| *b != 0));
    hdlr.push(0);
    let mut stsd = be32(&[1]);
    stsd.extend(entry);
    let empty = |k| full(k, 0, 0, &[0; 4]);
    let stbl = bx(b"stbl", &[full(b"stsd", 0, 0, &stsd), empty(b"stts"), empty(b"stsc"), full(b"stsz", 0, 0, &[0; 8]), empty(b"stco")].concat());
    let dref = full(b"dref", 0, 0, &[&be32(&[1])[..], &full(b"url ", 0, 1, &[])].concat());
    let minf = bx(b"minf", &[media_header.to_vec(), bx(b"dinf", &dref), stbl].concat());
    let mdhd = full(b"mdhd", 0, 0, &be32(&[0, 0, scale, 0, 0x55c4_0000]));
    let mdia = bx(b"mdia", &[mdhd, full(b"hdlr", 0, 0, &hdlr), minf].concat());
    bx(b"trak", &[full(b"tkhd", 0, if on { 3 } else { 2 }, &tkhd), mdia].concat())
}
