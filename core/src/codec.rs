//! The three picture formats Orbyte can make: H.264, HEVC (H.265) and AV1. Everything after the
//! encoder (streams, clips, recordings) only needs `Frame` and `Config`, so it works for all three.
use crate::h264;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum Codec {
    #[default]
    H264,
    Hevc,
    Av1,
}

impl Codec {
    /// From the name the interface uses.
    pub fn named(s: &str) -> Codec {
        match s {
            "HEVC" => Codec::Hevc,
            "AV1" => Codec::Av1,
            _ => Codec::H264,
        }
    }
    pub fn name(self) -> &'static str {
        ["H.264", "HEVC", "AV1"][self as usize]
    }
    /// The four letters RTMP and MP4 know it by.
    pub fn four(self) -> &'static [u8; 4] {
        [b"avc1", b"hvc1", b"av01"][self as usize]
    }
}

/// What a player needs before the first picture (avcC, hvcC or av1C).
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Config {
    pub codec: Codec,
    pub data: Vec<u8>,
}

/// One encoded picture, ready to send or save.
#[derive(Clone, Debug, Default)]
pub struct Frame {
    pub data: Vec<u8>,
    pub key: bool,
    /// Set on every keyframe, so a stream or file can start at any of them.
    pub config: Option<Config>,
    /// How long after its place in the file this picture is shown, in microseconds (B-frames).
    pub cts: u32,
}

/// Splits encoder output into frames, remembering headers that only came once.
#[derive(Default)]
pub struct Parser {
    codec: Codec,
    /// VPS (HEVC only), SPS and PPS; or the AV1 sequence header in the first place.
    sets: [Vec<u8>; 3],
}

impl Parser {
    pub fn new(codec: Codec) -> Parser {
        Parser { codec, ..Default::default() }
    }
    /// Does it know enough to start a stream?
    pub fn ready(&self) -> bool {
        self.config().is_some()
    }
    fn config(&self) -> Option<Config> {
        let [v, s, p] = &self.sets;
        let data = match self.codec {
            Codec::H264 if !s.is_empty() && !p.is_empty() => h264::avc_config(s, p),
            Codec::Hevc if !v.is_empty() && !s.is_empty() && !p.is_empty() => hevc_config(v, s, p)?,
            Codec::Av1 if !v.is_empty() => av1_config(v)?,
            _ => return None,
        };
        Some(Config { codec: self.codec, data })
    }
    pub fn frame(&mut self, d: &[u8]) -> Frame {
        let mut f = Frame::default();
        match self.codec {
            Codec::H264 => {
                let x = h264::parse_frame(d);
                if let Some(s) = x.sps {
                    self.sets[1] = s;
                }
                if let Some(p) = x.pps {
                    self.sets[2] = p;
                }
                (f.data, f.key) = (x.avcc, x.key);
            }
            Codec::Hevc => {
                f.data.reserve(d.len() + 16);
                for n in h264::nals(d).into_iter().filter(|n| n.len() > 2) {
                    match n[0] >> 1 & 0x3f {
                        t @ 32..=34 => self.sets[t as usize - 32] = n.to_vec(),
                        35..=38 => {} // delimiters and padding
                        t => {
                            f.key |= (16..=23).contains(&t);
                            f.data.extend_from_slice(&(n.len() as u32).to_be_bytes());
                            f.data.extend_from_slice(n);
                        }
                    }
                }
            }
            Codec::Av1 => {
                f.data.reserve(d.len());
                for o in obus(d) {
                    match o.kind {
                        2 | 15 => continue, // delimiter, padding
                        1 => self.sets[0] = whole(&o),
                        // A frame, or its header: is this a keyframe that is really coded here?
                        3 | 6 => f.key |= o.body.first().is_some_and(|b| b & 0xe0 == 0),
                        _ => {}
                    }
                    f.data.extend(whole(&o));
                }
            }
        }
        if f.key {
            f.config = self.config();
        }
        f
    }
}

// ── HEVC ──

/// HEVCDecoderConfigurationRecord for ordinary 8-bit 4:2:0 video, which is all Orbyte makes.
fn hevc_config(vps: &[u8], sps: &[u8], pps: &[u8]) -> Option<Vec<u8>> {
    // Drop the bytes that keep a start code from appearing by accident.
    let mut raw = Vec::with_capacity(32);
    for (i, b) in sps.iter().enumerate().take(48) {
        if *b == 3 && i >= 2 && sps[i - 1] == 0 && sps[i - 2] == 0 {
            continue;
        }
        raw.push(*b);
    }
    // two header bytes, one of ids and layers, then profile, tier and level
    let (layers, ptl) = (*raw.get(2)?, raw.get(3..15)?);
    let mut v = vec![1];
    v.extend_from_slice(ptl);
    v.extend([0xf0, 0, 0xfc, 0xfd, 0xf8, 0xf8, 0, 0]);
    v.push(((layers >> 1 & 7) + 1) << 3 | (layers & 1) << 2 | 3);
    v.push(3);
    for (kind, n) in [(32u8, vps), (33, sps), (34, pps)] {
        v.extend([0x80 | kind, 0, 1]);
        v.extend((n.len() as u16).to_be_bytes());
        v.extend_from_slice(n);
    }
    Some(v)
}

// ── AV1 ──

struct Obu<'a> {
    head: &'a [u8],
    kind: u8,
    body: &'a [u8],
}
/// The unit with its size written in, which files and streams require.
fn whole(o: &Obu) -> Vec<u8> {
    let mut v = vec![o.head[0] | 2];
    v.extend_from_slice(&o.head[1..]);
    let mut n = o.body.len();
    loop {
        let b = (n & 0x7f) as u8;
        n >>= 7;
        v.push(if n > 0 { b | 0x80 } else { b });
        if n == 0 {
            break;
        }
    }
    v.extend_from_slice(o.body);
    v
}
fn obus(mut d: &[u8]) -> Vec<Obu<'_>> {
    let mut out = vec![];
    while let Some(&h) = d.first() {
        let head = if h & 4 != 0 { 2 } else { 1 };
        if h & 0x80 != 0 || d.len() < head {
            break;
        }
        let (mut at, mut n) = (head, d.len() - head);
        if h & 2 != 0 {
            (n, at) = (0, head);
            for i in 0..8 {
                let Some(&b) = d.get(at) else { return out };
                at += 1;
                n |= ((b & 0x7f) as usize) << (i * 7);
                if b & 0x80 == 0 {
                    break;
                }
            }
        }
        let Some(body) = d.get(at..at + n) else { break };
        out.push(Obu { head: &d[..head], kind: h >> 3 & 15, body });
        d = &d[at + n..];
    }
    out
}

struct Bits<'a>(&'a [u8], usize);
impl Bits<'_> {
    fn get(&mut self, n: usize) -> Option<u32> {
        let mut v = 0;
        for _ in 0..n {
            v = v << 1 | (self.0.get(self.1 / 8)? >> (7 - self.1 % 8) & 1) as u32;
            self.1 += 1;
        }
        Some(v)
    }
}

/// AV1CodecConfigurationRecord, read from the sequence header.
fn av1_config(seq: &[u8]) -> Option<Vec<u8>> {
    let all = obus(seq);
    let mut b = Bits(all.first()?.body, 0);
    let profile = b.get(3)?;
    b.get(1)?;
    let (mut level, mut tier) = (0, 0);
    if b.get(1)? == 1 {
        level = b.get(5)?;
    } else {
        let mut delay = 0;
        if b.get(1)? == 1 {
            b.get(32)?;
            b.get(32)?;
            if b.get(1)? == 1 {
                let mut z = 0; // a number of its own length
                while b.get(1)? == 0 {
                    z += 1;
                }
                b.get(z)?;
            }
            if b.get(1)? == 1 {
                delay = b.get(5)? + 1;
                b.get(32)?;
                b.get(10)?;
            }
        }
        let _ = delay;
        b.get(1)?;
        b.get(5)?;
        b.get(12)?;
        level = b.get(5)?.max(level);
        if level > 7 {
            tier = b.get(1)?;
        }
    }
    let mut v = vec![0x81, (profile << 5 | level) as u8, (tier << 7) as u8 | 0x0c, 0];
    v.extend_from_slice(seq);
    Some(v)
}
