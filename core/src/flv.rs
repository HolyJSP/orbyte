//! FLV tag bodies, the payloads RTMP carries.
use crate::amf0::{self, Amf};
use crate::codec::{Codec, Config};
use bytes::Bytes;

/// H.264 uses the original layout. HEVC and AV1 use Enhanced RTMP: a flag and four letters.
pub fn video_header(c: &Config) -> Bytes {
    let mut v = match c.codec {
        Codec::H264 => vec![0x17, 0, 0, 0, 0],
        k => [&[0x90][..], k.four()].concat(),
    };
    v.extend_from_slice(&c.data);
    v.into()
}
/// Bytes before the picture itself in `video_frame`.
pub fn head_len(c: Codec) -> usize {
    if c == Codec::Hevc { 8 } else { 5 }
}
/// `cts` is in milliseconds.
pub fn video_frame(c: Codec, data: &[u8], key: bool, cts: u32) -> Bytes {
    let late = [(cts >> 16) as u8, (cts >> 8) as u8, cts as u8];
    let mut v = Vec::with_capacity(data.len() + 8);
    match c {
        Codec::H264 => v.extend([if key { 0x17 } else { 0x27 }, 1]),
        k => {
            v.push(if key { 0x91 } else { 0xa1 });
            v.extend(k.four());
        }
    }
    if c != Codec::Av1 {
        v.extend(late);
    }
    v.extend_from_slice(data);
    v.into()
}
pub fn aac_header(asc: &[u8]) -> Bytes {
    [&[0xaf, 0][..], asc].concat().into()
}
pub fn aac_frame(raw: &[u8]) -> Bytes {
    [&[0xaf, 1][..], raw].concat().into()
}
/// A second sound track (Enhanced RTMP multitrack audio, track 1). Twitch keeps it for the VOD.
fn track1(kind: u8, body: &[u8]) -> Bytes {
    [&[0x95, kind][..], b"mp4a", &[1], body].concat().into()
}
pub fn vod_header(asc: &[u8]) -> Bytes {
    track1(0, asc)
}
pub fn vod_frame(raw: &[u8]) -> Bytes {
    track1(1, raw)
}
pub fn metadata(codec: Codec, w: u32, h: u32, fps: u32, video_kbps: u32, audio_kbps: u32) -> Bytes {
    let n = |k: &str, v: f64| (k.to_string(), Amf::Number(v));
    let info = Amf::Object(vec![
        n("width", w as f64),
        n("height", h as f64),
        n("framerate", fps as f64),
        n("videodatarate", video_kbps as f64),
        n("videocodecid", if codec == Codec::H264 { 7.0 } else { u32::from_be_bytes(*codec.four()) as f64 }),
        n("audiodatarate", audio_kbps as f64),
        n("audiosamplerate", 48000.0),
        n("audiosamplesize", 16.0),
        n("audiocodecid", 10.0),
        ("stereo".into(), Amf::Bool(true)),
        ("encoder".into(), Amf::Str("Orbyte".into())),
    ]);
    amf0::encode(&[Amf::str("@setDataFrame"), Amf::str("onMetaData"), info]).into()
}
