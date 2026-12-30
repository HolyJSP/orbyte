//! AAC-LC encoding (Fraunhofer FDK AAC), 48 kHz stereo.
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use fdk_aac::enc::{AudioObjectType, BitRate, ChannelMode, Encoder, EncoderParams, Transport};

pub const FRAME: usize = 1024;
pub const RATE: u32 = 48000;

pub struct Aac {
    enc: Encoder,
    pcm: Vec<i16>,
    pub asc: Vec<u8>,
    /// Samples the encoder adds before the first real one.
    pub delay: u32,
}

impl Aac {
    pub fn new(kbps: u32) -> Result<Aac, String> {
        let enc = Encoder::new(EncoderParams {
            bit_rate: BitRate::Cbr(kbps * 1000),
            sample_rate: RATE,
            transport: Transport::Raw,
            channels: ChannelMode::Stereo,
            audio_object_type: AudioObjectType::Mpeg4LowComplexity,
        })
        .map_err(|e| format!("AAC encoder: {e:?}"))?;
        let info = enc.info().map_err(|e| format!("AAC encoder: {e:?}"))?;
        let asc = info.confBuf[..info.confSize as usize].to_vec();
        Ok(Aac { delay: info.nDelay, enc, pcm: Vec::new(), asc })
    }

    /// Feed interleaved stereo; returns finished frames of 1024 samples each.
    pub fn push(&mut self, pcm: &[f32]) -> Vec<Vec<u8>> {
        self.pcm.extend(pcm.iter().map(|s| (s.clamp(-1.0, 1.0) * 32767.0) as i16));
        let mut out = Vec::new();
        let mut buf = [0u8; 2048];
        while self.pcm.len() >= FRAME * 2 {
            let Ok(r) = self.enc.encode(&self.pcm[..FRAME * 2], &mut buf) else {
                self.pcm.clear();
                break;
            };
            self.pcm.drain(..r.input_consumed.max(1));
            if r.output_size > 0 {
                out.push(buf[..r.output_size].to_vec());
            }
        }
        out
    }
}

/// Encodes several mixes, and does the work once for those that sound the same.
///
/// Live, the Twitch VOD and the recording usually are one mix, and separate tracks are often all
/// silent. A mix gets an encoder of its own the moment it differs. That one first hears the last few
/// blocks, so it carries on where the shared one was and the change can't be heard.
pub struct Bank {
    kbps: u32,
    all: Vec<Voice>,
    /// Which encoder each mix listens to.
    on: HashMap<String, u32>,
    next: u32,
}
struct Voice {
    id: u32,
    aac: Aac,
    t0: u64,
    made: u64,
    last: VecDeque<Vec<f32>>,
    /// An encoder that has had the same sound, and for how many blocks.
    twin: (u32, u32),
}
pub type Made = (u64, Arc<[u8]>);

/// Blocks a new encoder hears first. It looks two back, and needs a little more to settle.
const WARM: usize = 6;
/// Two mixes share again after this many equal blocks, about a second.
const JOIN: u32 = 47;

impl Bank {
    pub fn new(kbps: u32) -> Bank {
        Bank { kbps, all: vec![], on: HashMap::new(), next: 0 }
    }
    /// How many encoders are at work.
    pub fn working(&self) -> usize {
        self.all.len()
    }
    pub fn clear(&mut self) {
        *self = Bank::new(self.kbps);
    }
    /// One block of every mix wanted now, by name, with the time it starts. `early` is how far behind
    /// the sound already is, in samples. Returns each one's finished frames, in the same order.
    pub fn push(&mut self, at: u64, early: u32, mixes: &[(&str, &[f32])]) -> Vec<Vec<Made>> {
        self.on.retain(|k, _| mixes.iter().any(|m| m.0 == k));
        self.all.retain(|v| self.on.values().any(|id| *id == v.id));
        // The encoders used this round, and the mix each one takes.
        let mut lead: Vec<(u32, usize)> = Vec::with_capacity(mixes.len());
        for (i, (name, pcm)) in mixes.iter().enumerate() {
            let has = self.on.get(*name).copied();
            let id = match has {
                Some(id) => match lead.iter().find(|l| l.0 == id) {
                    Some(l) if mixes[l.1].1 != *pcm => self.split(id),
                    Some(_) => continue,
                    None => Some(id),
                },
                None => match lead.iter().find(|l| mixes[l.1].1 == *pcm).copied() {
                    Some(l) => {
                        self.on.insert(name.to_string(), l.0);
                        continue;
                    }
                    None => self.add(at, 0, VecDeque::new()),
                },
            };
            let Some(id) = id else { continue };
            self.on.insert(name.to_string(), id);
            lead.push((id, i));
        }
        self.join(&mut lead, mixes);
        let mut made: Vec<(u32, Vec<Made>)> = Vec::with_capacity(lead.len());
        for (id, i) in lead {
            if let Some(v) = self.all.iter_mut().find(|v| v.id == id) {
                made.push((id, v.push(mixes[i].1, early)));
            }
        }
        mixes.iter().map(|m| self.on.get(m.0).and_then(|id| made.iter().find(|x| x.0 == *id)).map(|x| x.1.clone()).unwrap_or_default()).collect()
    }
    fn add(&mut self, t0: u64, made: u64, last: VecDeque<Vec<f32>>) -> Option<u32> {
        let mut aac = Aac::new(self.kbps).ok()?;
        last.iter().for_each(|b| drop(aac.push(b)));
        self.next += 1;
        self.all.push(Voice { id: self.next, aac, t0, made, last, twin: (0, 0) });
        Some(self.next)
    }
    fn split(&mut self, from: u32) -> Option<u32> {
        let v = self.all.iter().find(|v| v.id == from)?;
        let (t0, made, last) = (v.t0, v.made, v.last.clone());
        self.add(t0, made, last)
    }
    fn join(&mut self, lead: &mut Vec<(u32, usize)>, mixes: &[(&str, &[f32])]) {
        let mut n = 1;
        while n < lead.len() {
            let (id, i) = lead[n];
            let same = lead[..n].iter().find(|l| mixes[l.1].1 == mixes[i].1).map(|l| l.0);
            let Some(v) = self.all.iter_mut().find(|v| v.id == id) else { break };
            v.twin = match same {
                Some(s) if s == v.twin.0 => (s, v.twin.1 + 1),
                Some(s) => (s, 1),
                None => (0, 0),
            };
            if v.twin.1 > JOIN {
                let to = v.twin.0;
                self.on.values_mut().filter(|x| **x == id).for_each(|x| *x = to);
                self.all.retain(|v| v.id != id);
                lead.remove(n);
            } else {
                n += 1;
            }
        }
    }
}
impl Voice {
    fn push(&mut self, pcm: &[f32], early: u32) -> Vec<Made> {
        let mut b = if self.last.len() < WARM { Vec::with_capacity(pcm.len()) } else { self.last.pop_front().unwrap() };
        b.clear();
        b.extend_from_slice(pcm);
        self.last.push_back(b);
        let lag = (self.aac.delay + early) as i64;
        let (t0, frames) = (self.t0 as i64, self.aac.push(pcm));
        frames
            .into_iter()
            .map(|f| {
                let us = t0 + (self.made as i64 * FRAME as i64 - lag) * 1000 / 48;
                self.made += 1;
                (us.max(0) as u64, f.into())
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fdk_aac::dec::{Decoder, Transport as From};

    /// Voice-like sound: a few moving tones and some hiss.
    fn sound(b: usize, kind: usize) -> Vec<f32> {
        (0..FRAME)
            .flat_map(|i| {
                let t = (b * FRAME + i) as f32 / RATE as f32;
                let hiss = ((t * 7919.7 + kind as f32).sin() * 43758.547).fract() * 0.01;
                let v = (t * 6.283 * (220.0 + 60.0 * kind as f32)).sin() * 0.25 * (0.6 + 0.4 * (t * 9.0).sin()) + (t * 6.283 * 1310.0).sin() * 0.05 + hiss;
                [v, v * 0.9]
            })
            .collect()
    }
    fn heard(asc: &[u8], frames: &[Arc<[u8]>]) -> Vec<i16> {
        let mut d = Decoder::new(From::Raw);
        d.config_raw(asc).unwrap();
        let (mut out, mut b) = (vec![], [0i16; 4096]);
        for f in frames {
            d.fill(f).unwrap();
            if d.decode_frame(&mut b).is_ok() {
                out.extend_from_slice(&b[..d.decoded_frame_size()]);
            }
        }
        out
    }
    /// Loudest difference, 0 to 1.
    fn apart(a: &[i16], b: &[i16]) -> f32 {
        assert!(a.len() == b.len() && a.len() > 100_000, "{} {}", a.len(), b.len());
        a.iter().zip(b).map(|(x, y)| (*x as i32 - *y as i32).abs()).max().unwrap() as f32 / 32768.0
    }

    #[test]
    fn same_sound_is_encoded_once_and_parts_unheard() {
        let mut bank = Bank::new(160);
        let mut alone = [Aac::new(160).unwrap(), Aac::new(160).unwrap()];
        let asc = alone[0].asc.clone();
        let (mut got, mut want): ([Vec<Arc<[u8]>>; 2], [Vec<Arc<[u8]>>; 2]) = Default::default();
        let (mut times, mut working) = (vec![], vec![]);
        for b in 0..300 {
            // The VOD loses the music for a while, then has it again.
            let live = sound(b, 1);
            let vod = if (100..150).contains(&b) { sound(b, 3) } else { live.clone() };
            let r = bank.push(b as u64 * 1024 * 1000 / 48, 0, &[("live", &live), ("vod", &vod)]);
            assert_eq!(r[0].len(), r[1].len());
            assert!(r[0].iter().zip(&r[1]).all(|(a, b)| a.0.abs_diff(b.0) <= 1)); // the same moments
            times.extend(r[0].iter().map(|x| x.0));
            for i in 0..2 {
                got[i].extend(r[i].iter().map(|x| x.1.clone()));
                want[i].extend(alone[i].push([&live, &vod][i]).into_iter().map(Into::into));
            }
            working.push(bank.working());
        }
        assert_eq!((working[99], working[100], working[190], working[299]), (1, 2, 2, 1));
        assert!(times.windows(2).all(|w| w[1] >= w[0]));
        assert_eq!(got[0], want[0]); // live never notices
        assert_eq!(got[1][..99], want[1][..99]);
        let d = apart(&heard(&asc, &got[1]), &heard(&asc, &want[1]));
        assert!(d < 0.02, "{d}");
    }
    #[test]
    fn mixes_come_and_go() {
        let mut bank = Bank::new(160);
        let (a, quiet) = (sound(0, 1), vec![0.0; FRAME * 2]);
        bank.push(0, 0, &[("rec", &a)]);
        for b in 1..20u64 {
            let r = bank.push(b * 21333, 0, &[("live", &a), ("rec", &a), ("t1", &quiet), ("t2", &quiet), ("t3", &quiet)]);
            assert_eq!(r.len(), 5);
        }
        // Recording had started before, so it keeps its own for the first second.
        assert_eq!(bank.working(), 3);
        for b in 20..80u64 {
            bank.push(b * 21333, 0, &[("live", &a), ("rec", &a), ("t1", &quiet), ("t2", &quiet), ("t3", &quiet)]);
        }
        assert_eq!(bank.working(), 2);
        // The one that led leaves; the other carries on with the next frame, not from the start.
        let r = bank.push(80 * 21333, 0, &[("rec", &a), ("t2", &quiet)]);
        assert!(r[0].len() == 1 && r[0][0].0 > 70 * 21333 && bank.working() == 2);
        bank.push(81 * 21333, 0, &[]);
        assert_eq!(bank.working(), 0);
    }
}
