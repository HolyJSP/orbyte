//! Mixes every sound into a live bus and a recording bus.
use crate::dsp::Chain;
use crate::state::Channel;
use std::collections::{HashMap, VecDeque};

/// Captured sound waiting to be mixed. Capture threads push, the mixer pulls.
#[derive(Default)]
pub struct Feed {
    q: VecDeque<f32>,
    primed: bool,
}
/// Buffered before playing (hides capture jitter), and the most kept (stops latency growing).
pub const PRIME: usize = 48 * 40 * 2;
const MAX: usize = 48 * 200 * 2;

impl Feed {
    pub fn push(&mut self, pcm: &[f32]) {
        self.q.extend(pcm);
        if self.q.len() > MAX {
            let cut = (self.q.len() - PRIME) & !1;
            self.q.drain(..cut);
        }
    }
    pub fn pull(&mut self, out: &mut [f32]) {
        if !self.primed && self.q.len() < PRIME.max(out.len()) {
            return;
        }
        self.primed = self.q.len() >= out.len();
        let n = self.q.len().min(out.len());
        let (a, b) = self.q.as_slices();
        let cut = a.len().min(n);
        out[..cut].copy_from_slice(&a[..cut]);
        out[cut..n].copy_from_slice(&b[..n - cut]);
        out[n..].fill(0.0);
        self.q.drain(..n);
    }
}

/// Turns any sound into 48 kHz stereo, for video files made at other rates.
pub struct To48 {
    rate: f64,
    channels: usize,
    at: f64,
    last: [f32; 2],
}
impl To48 {
    pub fn new(rate: u32, channels: u32) -> To48 {
        To48 { rate: rate.max(1) as f64, channels: channels.max(1) as usize, at: 0.0, last: [0.0; 2] }
    }
    pub fn push(&mut self, pcm: &[f32]) -> Vec<f32> {
        let step = self.rate / 48000.0;
        let mut out = Vec::with_capacity((pcm.len() as f64 / self.channels as f64 / step) as usize * 2 + 4);
        for f in pcm.chunks_exact(self.channels) {
            // 5.1: front left and right, plus the middle where voices are
            let c = if self.channels >= 5 { f[2] * 0.7 } else { 0.0 };
            let now = [f[0] + c, if self.channels > 1 { f[1] } else { f[0] } + c];
            while self.at < 1.0 {
                let t = self.at as f32;
                out.extend([0, 1].map(|i| self.last[i] + (now[i] - self.last[i]) * t));
                self.at += step;
            }
            self.at -= 1.0;
            self.last = now;
        }
        out
    }
}

#[derive(Default)]
pub struct Mixer {
    chains: HashMap<String, Chain>,
    gains: HashMap<String, f32>,
    voice_hold: u32,
}

pub struct Mixed {
    pub live: Vec<f32>,
    /// What the Twitch VOD keeps: live sound minus anything left out of it.
    pub vod: Vec<f32>,
    pub rec: Vec<f32>,
    /// Each sound by itself, after its effects and fader. Only when asked for.
    pub each: Vec<(String, Vec<f32>)>,
    /// (channel id, peak 0..1)
    pub peaks: Vec<(String, f32)>,
}

/// Fader position to gain: the same curve the interface shows (100 is 0 dB, 0 is off).
pub fn fader(v: f32) -> f32 {
    if v < 1.0 { 0.0 } else { crate::dsp::db((v.min(100.0) - 100.0) * 0.6) }
}

/// The highest sample. Eight at a time, which the processor can do in one go.
fn loudest(b: &[f32]) -> f32 {
    let mut top = [0f32; 8];
    let (all, rest) = b.as_chunks::<8>();
    for c in all {
        for i in 0..8 {
            let v = c[i].abs();
            top[i] = if v > top[i] { v } else { top[i] };
        }
    }
    top.into_iter().chain(rest.iter().map(|s| s.abs())).fold(0.0, f32::max)
}

impl Mixer {
    /// `pull` fills a buffer with a channel's captured sound.
    pub fn mix(&mut self, ch: &[Channel], frames: usize, split: bool, mut pull: impl FnMut(&str, &mut [f32])) -> Mixed {
        let n = frames * 2;
        let mut m = Mixed { live: vec![0.0; n], vod: vec![0.0; n], rec: vec![0.0; n], each: vec![], peaks: Vec::with_capacity(ch.len()) };
        self.chains.retain(|k, _| ch.iter().any(|c| c.id == *k));
        self.gains.retain(|k, _| ch.iter().any(|c| c.id == *k));
        let voice = self.voice_hold > 0;
        self.voice_hold = self.voice_hold.saturating_sub(1);
        for c in ch {
            let mut b = vec![0.0; n];
            pull(&c.id, &mut b);
            self.chains.entry(c.id.clone()).or_default().run(&c.fx, voice, &mut b);
            let to = if c.mute || c.away { 0.0 } else { fader(c.v) };
            let from = self.gains.insert(c.id.clone(), to).unwrap_or(to);
            if from != to {
                for (i, s) in b.iter_mut().enumerate() {
                    *s *= from + (to - from) * (i / 2) as f32 / frames as f32; // no clicks on fader moves
                }
            } else if to != 1.0 {
                b.iter_mut().for_each(|s| *s *= to);
            }
            let peak = loudest(&b);
            if c.mic && peak > 0.03 {
                self.voice_hold = (24000 / frames.max(1)) as u32; // half a second
            }
            for (bus, on) in [(&mut m.live, c.r.live), (&mut m.vod, c.r.live && c.r.vod), (&mut m.rec, c.r.rec)] {
                if on {
                    bus.iter_mut().zip(&b).for_each(|(o, s)| *o += s);
                }
            }
            if split {
                m.each.push((c.id.clone(), b));
            }
            m.peaks.push((c.id.clone(), peak.min(1.0)));
        }
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Effect, Routes};
    fn chan(id: &str, live: bool, rec: bool) -> Channel {
        Channel { id: id.into(), v: 100.0, r: Routes { live, vod: false, rec }, ..Default::default() }
    }
    #[test]
    fn routes_mutes_and_ducks() {
        let mut m = Mixer::default();
        let mut ch = vec![chan("mic", true, true), chan("music", true, false)];
        ch[0].mic = true;
        ch[1].fx = vec![Effect { k: "duck".into(), on: true, v: vec![20.0] }];
        let mut go = |ch: &[Channel]| {
            let mut r = None;
            for _ in 0..160 {
                r = Some(m.mix(ch, 1024, true, |id, b| b.fill(if id == "mic" { 0.25 } else { 0.5 })));
            }
            r.unwrap()
        };
        let r = go(&ch);
        assert!((r.live[2000] - 0.3).abs() < 0.01, "{}", r.live[2000]); // music ducked to 0.05
        assert!((r.rec[2000] - 0.25).abs() < 1e-3); // music isn't recorded
        ch[0].mute = true;
        let r = go(&ch);
        assert!((r.live[2000] - 0.5).abs() < 0.01 && r.rec[2000] == 0.0);
        assert_eq!(r.vod[2000], 0.0); // left out of the VOD
        assert!((r.each[1].1[2000] - 0.5).abs() < 0.01 && r.each[0].1[2000] == 0.0);
        (ch[0].mute, ch[0].away) = (false, true); // a scene that doesn't use the mic
        assert_eq!(go(&ch).rec[2000], 0.0);
    }
    #[test]
    fn feed_primes_and_caps() {
        let mut f = Feed::default();
        let mut b = [9.0; 8];
        f.push(&[1.0; 100]);
        f.pull(&mut b);
        assert_eq!(b, [9.0; 8]); // not enough yet: buffer untouched
        f.push(&vec![1.0; MAX * 2]);
        assert!(f.q.len() <= PRIME + 1);
        f.pull(&mut b);
        assert_eq!(b, [1.0; 8]);
    }
    #[test]
    fn feed_keeps_order_when_it_wraps_and_runs_dry() {
        let mut f = Feed::default();
        let (mut n, mut want) = (0f32, 0f32);
        f.push(&vec![0.0; PRIME]);
        let mut b = vec![0.0; PRIME];
        f.pull(&mut b);
        for _ in 0..40 {
            f.push(&(0..3000).map(|_| { n += 1.0; n }).collect::<Vec<_>>());
            let mut b = [0.0; 3000];
            f.pull(&mut b);
            for s in b.iter().filter(|s| **s != 0.0) {
                want += 1.0;
                assert_eq!(*s, want);
            }
        }
        assert!(want > 100_000.0);
        f.push(&vec![5.0; PRIME + 10]);
        let mut b = vec![9.0; PRIME + 9000];
        f.primed = true;
        f.pull(&mut b);
        assert_eq!(b.last(), Some(&0.0)); // too little sound: the rest is silence
        assert_eq!(loudest(&[0.1, -0.9, 0.2, 0.0, 0.0, 0.0, 0.0, 0.3, 0.4, -0.95]), 0.95);
    }
    #[test]
    fn converts_to_48k_stereo() {
        for (rate, ch) in [(44100u32, 1u32), (48000, 2), (96000, 6)] {
            let mut c = To48::new(rate, ch);
            let one: Vec<f32> = (0..rate).flat_map(|i| vec![(i as f32 * 440.0 * std::f32::consts::TAU / rate as f32).sin() * 0.5; ch as usize]).collect();
            let out: Vec<f32> = one.chunks(999 * ch as usize).flat_map(|p| c.push(p)).collect();
            assert!((out.len() as i64 - 96000).abs() <= 4, "{}", out.len());
            let ups = out.chunks_exact(2).map(|f| f[0]).collect::<Vec<_>>().windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
            assert!((439..=441).contains(&ups), "{ups}");
        }
    }
}
