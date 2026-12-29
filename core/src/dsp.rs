//! Audio effects, 48 kHz interleaved stereo.
use crate::state::Effect;
use nnnoiseless::DenoiseState;
use std::collections::VecDeque;

const SR: f32 = 48000.0;
pub fn db(v: f32) -> f32 {
    10f32.powf(v / 20.0)
}
/// Smoothing factor for a time in milliseconds.
fn coef(ms: f32) -> f32 {
    (-1.0 / (SR * ms / 1000.0)).exp()
}

#[derive(Default, Clone, Copy)]
struct Biquad {
    c: [f32; 5],
    z: [[f32; 2]; 2],
}
impl Biquad {
    fn set(&mut self, b: [f32; 3], a: [f32; 3]) {
        self.c = [b[0] / a[0], b[1] / a[0], b[2] / a[0], a[1] / a[0], a[2] / a[0]];
    }
    /// kind: 0 low shelf, 1 peak, 2 high shelf (RBJ cookbook)
    fn tune(&mut self, kind: u8, hz: f32, gain: f32) {
        let a = 10f32.powf(gain / 40.0);
        let w = std::f32::consts::TAU * hz / SR;
        let (s, c) = w.sin_cos();
        if kind == 1 {
            let al = s / 1.4;
            return self.set([1.0 + al * a, -2.0 * c, 1.0 - al * a], [1.0 + al / a, -2.0 * c, 1.0 - al / a]);
        }
        let k = 2.0 * a.sqrt() * (s / 2.0 * std::f32::consts::SQRT_2);
        let m = if kind == 0 { 1.0 } else { -1.0 };
        self.set(
            [a * ((a + 1.0) - m * (a - 1.0) * c + k), m * 2.0 * a * ((a - 1.0) - m * (a + 1.0) * c), a * ((a + 1.0) - m * (a - 1.0) * c - k)],
            [(a + 1.0) + m * (a - 1.0) * c + k, -m * 2.0 * ((a - 1.0) + m * (a + 1.0) * c), (a + 1.0) + m * (a - 1.0) * c - k],
        );
    }
    fn run(&mut self, ch: usize, x: f32) -> f32 {
        let [b0, b1, b2, a1, a2] = self.c;
        let z = &mut self.z[ch];
        let y = b0 * x + z[0];
        z[0] = b1 * x - a1 * y + z[1];
        z[1] = b2 * x - a2 * y;
        y
    }
}

enum Unit {
    /// A mic is one sound on both sides, so one pass does for both until the sides differ (`wide`).
    /// `still` counts blocks of silence, which need no work once the last sound has faded.
    Noise { st: [Box<DenoiseState<'static>>; 2], wide: bool, still: u32, inp: VecDeque<f32>, out: VecDeque<f32> },
    Gate { env: f32, gain: f32, open: bool },
    Comp { env: f32 },
    Limit { gain: f32 },
    Eq([Biquad; 3], [f32; 3]),
    Gain,
    Duck { gain: f32 },
    Sync(VecDeque<f32>),
}

#[derive(Default)]
pub struct Chain {
    units: Vec<(String, Unit)>,
}


fn build(k: &str) -> Option<Unit> {
    Some(match k {
        "noise" => Unit::Noise { st: [DenoiseState::new(), DenoiseState::new()], wide: false, still: 0, inp: VecDeque::new(), out: VecDeque::new() },
        "gate" => Unit::Gate { env: 0.0, gain: 0.0, open: false },
        "comp" => Unit::Comp { env: 0.0 },
        "limit" => Unit::Limit { gain: 1.0 },
        "eq" => Unit::Eq(Default::default(), [f32::NAN; 3]),
        "gain" => Unit::Gain,
        "duck" => Unit::Duck { gain: 1.0 },
        "sync" => Unit::Sync(VecDeque::new()),
        _ => return None,
    })
}

impl Chain {
    /// Run the enabled effects in order. `voice` says whether a mic is active right now.
    pub fn run(&mut self, fx: &[Effect], voice: bool, buf: &mut [f32]) {
        let want: Vec<&Effect> = fx.iter().filter(|f| f.on).collect();
        if want.len() != self.units.len() || want.iter().zip(&self.units).any(|(a, b)| a.k != b.0) {
            let mut old = std::mem::take(&mut self.units);
            for f in &want {
                let keep = old.iter().position(|(k, _)| *k == f.k).map(|i| old.swap_remove(i));
                if let Some(u) = keep.or_else(|| build(&f.k).map(|u| (f.k.clone(), u))) {
                    self.units.push(u);
                }
            }
        }
        for (k, u) in &mut self.units {
            let Some(f) = want.iter().find(|f| f.k == *k) else { continue };
            let p = |i: usize, d: f32| f.v.get(i).copied().filter(|v| v.is_finite()).unwrap_or(d);
            match u {
                Unit::Gain => {
                    let g = db(p(0, 0.0).clamp(-60.0, 40.0));
                    buf.iter_mut().for_each(|s| *s *= g);
                }
                Unit::Gate { env, gain, open } => {
                    let (o, c) = (db(p(0, -38.0)), db(p(1, -44.0).min(p(0, -38.0))));
                    let (rel, up, down) = (coef(80.0), coef(5.0), coef(120.0));
                    for s in buf.chunks_exact_mut(2) {
                        let x = s[0].abs().max(s[1].abs());
                        *env = if x > *env { x } else { *env * rel };
                        *open = if *open { *env > c } else { *env > o };
                        let t = *open as u8 as f32;
                        *gain = t + (*gain - t) * if *open { up } else { down };
                        s[0] *= *gain;
                        s[1] *= *gain;
                    }
                }
                Unit::Comp { env } => {
                    let (thr, ratio) = (db(p(0, -18.0)), p(1, 4.0).max(1.0));
                    let bend = 1.0 / ratio - 1.0;
                    let (att, rel) = (coef(6.0), coef(80.0));
                    for s in buf.chunks_exact_mut(2) {
                        let x = s[0].abs().max(s[1].abs());
                        *env = x + (*env - x) * if x > *env { att } else { rel };
                        if *env > thr {
                            let g = (*env / thr).powf(bend);
                            s[0] *= g;
                            s[1] *= g;
                        }
                    }
                }
                Unit::Limit { gain } => {
                    let (max, rel) = (db(p(0, -1.0).min(0.0)), coef(60.0));
                    for s in buf.chunks_exact_mut(2) {
                        let x = s[0].abs().max(s[1].abs());
                        let need = if x > max { max / x } else { 1.0 };
                        *gain = if need < *gain { need } else { (1.0 + (*gain - 1.0) * rel).min(need) };
                        s[0] *= *gain;
                        s[1] *= *gain;
                    }
                }
                Unit::Eq(b, set) => {
                    let now = [p(0, 0.0), p(1, 0.0), p(2, 0.0)];
                    if now != *set {
                        b[0].tune(0, 160.0, now[0]);
                        b[1].tune(1, 1200.0, now[1]);
                        b[2].tune(2, 6000.0, now[2]);
                        *set = now;
                    }
                    for s in buf.chunks_exact_mut(2) {
                        for ch in 0..2 {
                            s[ch] = b.iter_mut().fold(s[ch], |x, q| q.run(ch, x));
                        }
                    }
                }
                Unit::Duck { gain } => {
                    let t = if voice { db(-p(0, 12.0).max(0.0)) } else { 1.0 };
                    let c = coef(if voice { 40.0 } else { 350.0 });
                    for s in buf.chunks_exact_mut(2) {
                        *gain = t + (*gain - t) * c;
                        s[0] *= *gain;
                        s[1] *= *gain;
                    }
                }
                Unit::Sync(q) => {
                    let n = (p(0, 0.0).clamp(0.0, 5000.0) * SR / 1000.0) as usize * 2;
                    q.extend(buf.iter());
                    while q.len() < n + buf.len() {
                        q.push_front(0.0);
                    }
                    while q.len() > n + buf.len() {
                        q.pop_front();
                    }
                    for s in buf.iter_mut() {
                        *s = q.pop_front().unwrap_or(0.0);
                    }
                }
                Unit::Noise { st, wide, still, inp, out } => {
                    const N: usize = DenoiseState::FRAME_SIZE;
                    let mix = p(0, 60.0).clamp(0.0, 100.0) / 100.0;
                    inp.extend(buf.iter());
                    while inp.len() >= N * 2 {
                        let mut dry = [[0f32; N]; 2];
                        for (i, s) in inp.drain(..N * 2).enumerate() {
                            dry[i % 2][i / 2] = s * 32767.0;
                        }
                        *still = if dry.iter().flatten().all(|s| *s == 0.0) { still.saturating_add(1) } else { 0 };
                        if *still > 100 {
                            out.extend([0.0; N * 2]);
                            continue;
                        }
                        if !*wide && dry[0] != dry[1] {
                            *wide = true;
                            st[1] = st[0].clone();
                        }
                        let mut done = [[0f32; N]; 2];
                        for ch in 0..1 + *wide as usize {
                            st[ch].process_frame(&mut done[ch], &dry[ch]);
                            for (d, w) in dry[ch].iter().zip(done[ch].iter_mut()) {
                                *w = (d + (*w - d) * mix) / 32767.0;
                            }
                        }
                        if !*wide {
                            done[1] = done[0];
                        }
                        for i in 0..N {
                            out.extend([done[0][i], done[1][i]]);
                        }
                    }
                    let short = buf.len().saturating_sub(out.len());
                    for (i, s) in buf.iter_mut().enumerate() {
                        *s = if i < short { 0.0 } else { out.pop_front().unwrap_or(0.0) };
                    }
                }
            }
        }
        for s in buf.iter_mut() {
            if !s.is_finite() {
                *s = 0.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fx(k: &str, v: &[f32]) -> Vec<Effect> {
        vec![Effect { k: k.into(), on: true, v: v.to_vec() }]
    }
    fn tone(hz: f32, amp: f32, n: usize) -> Vec<f32> {
        (0..n).flat_map(|i| [(i as f32 * hz * std::f32::consts::TAU / SR).sin() * amp; 2]).collect()
    }
    fn peak(b: &[f32]) -> f32 {
        b.iter().fold(0.0, |a, s| a.max(s.abs()))
    }
    fn run(f: &[Effect], voice: bool, mut b: Vec<f32>) -> Vec<f32> {
        let mut c = Chain::default();
        b.chunks_mut(960).for_each(|x| c.run(f, voice, x));
        b.split_off(b.len() / 2) // settled half
    }
    #[test]
    fn effects_do_what_they_say() {
        let n = 48000;
        assert!((peak(&run(&fx("gain", &[6.0]), false, tone(440.0, 0.2, n))) - 0.399).abs() < 0.01);
        assert!(peak(&run(&fx("gate", &[-38.0, -44.0]), false, tone(440.0, 0.003, n))) < 1e-3);
        assert!(peak(&run(&fx("gate", &[-38.0, -44.0]), false, tone(440.0, 0.3, n))) > 0.29);
        assert!(peak(&run(&fx("limit", &[-6.0]), false, tone(440.0, 1.0, n))) < 0.502);
        let c = peak(&run(&fx("comp", &[-20.0, 4.0]), false, tone(440.0, 1.0, n)));
        assert!((0.15..0.25).contains(&c), "{c}"); // 20 dB over at 4:1 = 15 dB down
        let d = peak(&run(&fx("duck", &[12.0]), true, tone(440.0, 0.5, n)));
        assert!((d - 0.125).abs() < 0.01, "{d}");
        assert!(peak(&run(&fx("duck", &[12.0]), false, tone(440.0, 0.5, n))) > 0.49);
    }
    /// The short cuts in noise removal must not be heard: the same sound as doing all the work.
    #[test]
    fn noise_removal_shortcuts_change_nothing() {
        const N: usize = DenoiseState::FRAME_SIZE;
        let mut seed = 88172645463325252u64;
        let mut hiss = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            ((seed as f64 / u64::MAX as f64) as f32 - 0.5) * 0.1
        };
        // Two seconds from a mic, two of silence, one more from the mic, then real stereo.
        let all: Vec<f32> = (0..300_000)
            .flat_map(|i| {
                let v = (i as f32 * 0.02).sin() * 0.2 + hiss();
                match i / 48_000 { 2 | 3 => [0.0; 2], 0..=4 => [v; 2], _ => [v, v * 0.5 + hiss()] }
            })
            .collect();
        let mut st = [DenoiseState::new(), DenoiseState::new()];
        let mut want = Vec::new();
        for b in all.chunks_exact(N * 2) {
            let mut done = [[0f32; N]; 2];
            for ch in 0..2 {
                let dry: Vec<f32> = b.iter().skip(ch).step_by(2).map(|s| s * 32767.0).collect();
                st[ch].process_frame(&mut done[ch], &dry);
            }
            want.extend((0..N).flat_map(|i| [done[0][i] / 32767.0, done[1][i] / 32767.0]));
        }
        let (mut c, mut got) = (Chain::default(), all.clone());
        got.truncate(want.len());
        got.chunks_mut(N * 2).for_each(|x| c.run(&fx("noise", &[100.0]), false, x));
        let worst = got.iter().zip(&want).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        assert!(worst < 1e-5, "{worst}");
    }
    #[test]
    fn compressor_follows_the_textbook() {
        let mut c = Chain::default();
        let (att, rel) = (coef(6.0), coef(80.0));
        let mut env = 0f32;
        let mut b: Vec<f32> = (0..20_000).flat_map(|i| [(i as f32 * 0.05).sin() * (i as f32 / 20_000.0); 2]).collect();
        let dry = b.clone();
        c.run(&fx("comp", &[-20.0, 4.0]), false, &mut b);
        for (d, w) in dry.chunks_exact(2).zip(b.chunks_exact(2)) {
            let x = d[0].abs();
            env = x + (env - x) * if x > env { att } else { rel };
            let over = (20.0 * env.max(1e-6).log10() + 20.0).max(0.0);
            assert!((w[0] - d[0] * db(-over * 0.75)).abs() < 1e-5);
        }
    }
    #[test]
    fn eq_moves_only_its_band() {
        let rms = |b: &[f32]| (b.iter().map(|s| s * s).sum::<f32>() / b.len() as f32).sqrt();
        let at = |hz, v: [f32; 3]| rms(&run(&fx("eq", &v), false, tone(hz, 0.1, 48000))) / rms(&tone(hz, 0.1, 48000));
        assert!((at(40.0, [12.0, 0.0, 0.0]) - 3.98).abs() < 0.25, "{}", at(40.0, [12.0, 0.0, 0.0]));
        assert!((at(8000.0, [12.0, 0.0, 0.0]) - 1.0).abs() < 0.05);
        assert!((at(1200.0, [0.0, -6.0, 0.0]) - 0.5).abs() < 0.03);
        assert!((at(16000.0, [0.0, 0.0, 6.0]) - 2.0).abs() < 0.15);
        assert!((at(100.0, [0.0, 0.0, 6.0]) - 1.0).abs() < 0.03);
    }
    #[test]
    fn sync_delays_and_noise_keeps_length() {
        let mut c = Chain::default();
        let mut all = Vec::new();
        for i in 0..20 {
            let mut b = vec![if i == 0 { 1.0 } else { 0.0 }; 960];
            c.run(&fx("sync", &[100.0]), false, &mut b);
            all.extend(b);
        }
        assert_eq!(all.iter().position(|s| *s > 0.5), Some(4800 * 2));
        // fan-like (low, rumbly) noise
        let (mut seed, mut lp) = (88172645463325252u64, 0f32);
        let hiss: Vec<f32> = (0..240000)
            .flat_map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                lp += ((seed as f64 / u64::MAX as f64) as f32 - 0.5 - lp) * 0.05;
                [lp * 0.4; 2]
            })
            .collect();
        let out = run(&fx("noise", &[100.0]), false, hiss.clone());
        let rms = |b: &[f32]| (b.iter().map(|s| s * s).sum::<f32>() / b.len() as f32).sqrt();
        assert!(rms(&out) < rms(&hiss) * 0.1, "{} vs {}", rms(&out), rms(&hiss));
    }
}
