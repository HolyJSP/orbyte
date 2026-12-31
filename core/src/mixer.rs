//! Mixes every sound into a live bus and a recording bus.
use crate::dsp::Chain;
use crate::state::Channel;
use std::collections::{HashMap, VecDeque};

/// Captured sound waiting to be mixed. Capture threads push, the mixer pulls.
///
/// A microphone has its own clock, which runs a hair faster or slower than the PC's. Over an hour that adds up to
/// a tenth of a second or more. So the amount waiting is watched, and when it creeps away from where it should be,
/// the sound is played up to 0.05% faster or slower until it's back. Nobody can hear that.
#[derive(Default)]
pub struct Feed {
    q: VecDeque<f32>,
    primed: bool,
    /// How much usually waits, in samples for each side.
    usual: f64,
    /// Speed difference right now: 0 most of the time, and then samples pass through untouched.
    bend: f64,
    /// Where between two samples it is, and the sample before.
    part: f64,
    last: [f32; 2],
}
/// Buffered before playing (hides capture jitter), and the most kept (stops latency growing).
pub const PRIME: usize = 48 * 40 * 2;
const MAX: usize = 48 * 200 * 2;
/// What should be waiting, and how far off is worth doing something about (6 ms), in samples for each side.
const LEVEL: f64 = (PRIME / 2 + 240) as f64;
const OFF: f64 = 288.0;
const BEND: f64 = 0.0005;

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
        if !self.primed {
            (self.usual, self.bend, self.part) = (LEVEL, 0.0, 0.0);
        }
        // Sound arrives in lumps, so go by the average over a few seconds.
        self.usual += ((self.q.len() / 2) as f64 - self.usual) / 200.0;
        let off = self.usual - LEVEL;
        if self.bend == 0.0 && off.abs() > OFF {
            self.bend = BEND * off.signum();
        }
        if self.bend != 0.0 {
            let done = off * self.bend <= 0.0; // back where it should be
            if !done || self.part != 0.0 {
                return self.bent(out, done);
            }
            self.bend = 0.0;
        }
        self.primed = self.q.len() >= out.len();
        let n = self.q.len().min(out.len());
        let (a, b) = self.q.as_slices();
        let cut = a.len().min(n);
        out[..cut].copy_from_slice(&a[..cut]);
        out[cut..n].copy_from_slice(&b[..n - cut]);
        out[n..].fill(0.0);
        if n > 0 {
            self.last = [self.q[n - 2], self.q[n - 1]];
        }
        self.q.drain(..n);
    }

    /// The same at a slightly different speed, with a smooth curve through the samples. `done` goes back to ordinary
    /// playing at the first place where that can't be heard: exactly on a sample.
    fn bent(&mut self, out: &mut [f32], mut done: bool) {
        let (step, have) = (1.0 + self.bend, self.q.len() / 2);
        let mut at = self.part;
        for (i, o) in out.as_chunks_mut::<2>().0.iter_mut().enumerate() {
            let n = at as usize;
            if n + 2 >= have {
                // Ran dry. Carry on when there's enough again.
                out[i * 2..].fill(0.0);
                self.q.clear();
                self.primed = false;
                return;
            }
            let t = (at - n as f64) as f32;
            for (s, o) in o.iter_mut().enumerate() {
                let x = |k: usize| self.q[(n + k) * 2 + s];
                let (a, b, c, d) = (if n == 0 { self.last[s] } else { self.q[(n - 1) * 2 + s] }, x(0), x(1), x(2));
                *o = if t == 0.0 { b } else { b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a))) };
            }
            let to = at + if self.bend == 0.0 { 1.0 } else { step };
            if done && self.bend != 0.0 && to.round() != at.round() && (to - to.round()).abs() <= BEND {
                (at, self.bend) = (to.round(), 0.0);
                done = false;
            } else {
                at = to;
            }
        }
        let n = at as usize;
        if n > 0 {
            self.last = [self.q[n * 2 - 2], self.q[n * 2 - 1]];
        }
        self.q.drain(..n * 2);
        self.part = if self.bend == 0.0 { 0.0 } else { at - n as f64 };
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
    /// (channel id, peak 0..1 on the left and right)
    pub peaks: Vec<(String, [f32; 2])>,
}

/// Fader position to gain: the same curve the interface shows (100 is 0 dB, 0 is off).
pub fn fader(v: f32) -> f32 {
    if v < 1.0 { 0.0 } else { crate::dsp::db((v.min(100.0) - 100.0) * 0.6) }
}

/// The highest sample on the left and on the right. Eight at a time, which the processor can do in one go.
fn loudest(b: &[f32]) -> [f32; 2] {
    let mut top = [0f32; 8];
    let (all, rest) = b.as_chunks::<8>();
    for c in all {
        for i in 0..8 {
            let v = c[i].abs();
            top[i] = if v > top[i] { v } else { top[i] };
        }
    }
    let mut out = [0f32; 2];
    for (i, v) in top.into_iter().enumerate().chain(rest.iter().map(|s| s.abs()).enumerate()) {
        out[i % 2] = out[i % 2].max(v);
    }
    out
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
            if c.mic && peak[0].max(peak[1]) > 0.03 {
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
            m.peaks.push((c.id.clone(), peak.map(|p| p.min(1.0))));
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
        assert_eq!(loudest(&[0.1, -0.9, 0.2, 0.0, 0.0, 0.0, 0.0, 0.3, 0.4, -0.95]), [0.4, 0.95]);
    }
    /// Two hours with a microphone whose clock is off, in lumps the size Windows gives them.
    #[test]
    fn a_wrong_clock_never_adds_up() {
        for ppm in [-300.0, -40.0, 0.0, 60.0, 300.0] {
            let (mut f, mut sent, mut n, mut last) = (Feed::default(), 0f64, 0u64, 0f32);
            let (mut worst, mut jump, mut quiet, mut same) = ((f64::MAX, 0f64), 0f32, 0, true);
            let mut b = [0.0; 2048];
            for block in 0..(2 * 3600 * 48000 / 1024u64) {
                sent += 1024.0 / 48000.0;
                while (n + 480) as f64 / (48000.0 * (1.0 + ppm / 1e6)) <= sent {
                    let l: Vec<f32> = (n..n + 480).flat_map(|i| [((i % 480) as f32 * std::f32::consts::TAU / 480.0 * 4.0).sin() * 0.5; 2]).collect();
                    n += 480;
                    f.push(&l);
                }
                let was = f.primed;
                f.pull(&mut b);
                if !was || block < 200 {
                    last = b[2046];
                    quiet += (block > 200) as u32;
                    continue;
                }
                same &= f.bend == 0.0 || block < 60 * 47; // the first minute may settle
                for s in b.as_chunks::<2>().0 {
                    jump = jump.max((s[0] - last).abs());
                    last = s[0];
                }
                let wait = f.q.len() as f64 / 96.0;
                worst = (worst.0.min(wait), worst.1.max(wait));
            }
            assert_eq!(quiet, 0, "{ppm}: it ran dry");
            assert!(worst.1 - worst.0 < 40.0 && worst.1 < 60.0, "{ppm}: {worst:?} ms waiting");
            assert!(jump < 0.0265, "{ppm}: a click of {jump}"); // the tone itself moves 0.0262 at most
            assert_eq!(same, ppm == 0.0, "{ppm}: a right clock is left alone");
        }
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
