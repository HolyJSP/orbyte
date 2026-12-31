//! Small decisions that keep Orbyte light: what the sound meters show, which sources nobody can see,
//! which camera mode is enough, and when to step back for a game.
use crate::look::Shape;
use crate::state::Quad;
use std::collections::HashMap;

/// Loudness on a meter: 0 is -54 dB, 1 is the loudest a sound can be.
pub fn loud(v: f32) -> f32 {
    if v > 0.002 { (1.0 + 20.0 * v.log10() / 54.0).clamp(0.0, 1.0) } else { 0.0 }
}

#[derive(Clone, Copy, Default, Debug)]
struct Bar {
    v: f32,
    top: f32,
    top_at: u64,
}
/// What the meters show, left and right. Bars jump up, fall at a steady number of dB a second and leave a mark at
/// the loudest moment.
#[derive(Default)]
pub struct Meters {
    bars: HashMap<String, ([Bar; 2], u64)>,
    at: u64,
}
impl Meters {
    /// New peaks, by channel, at `us`. `fall` is in dB a second. Says whether anything looks different now, and who
    /// just got too loud.
    pub fn step(&mut self, us: u64, peaks: &HashMap<String, [f32; 2]>, fall: f32) -> (bool, Vec<String>) {
        let drop = fall / 54.0 * (us.saturating_sub(self.at) as f32 / 1e6).min(1.0);
        self.at = us;
        let (mut moved, mut hot) = (false, vec![]);
        self.bars.retain(|k, b| peaks.contains_key(k) || b.0.iter().any(|b| b.v > 0.0 || b.top > 0.0));
        for (k, p) in peaks {
            if !self.bars.contains_key(k) {
                self.bars.insert(k.clone(), Default::default());
            }
            let (two, hot_at) = self.bars.get_mut(k).unwrap();
            for (b, p) in two.iter_mut().zip(p) {
                let was = (b.v, b.top);
                b.v = (b.v - drop).max(loud(*p));
                if b.v >= b.top {
                    (b.top, b.top_at) = (b.v, us);
                } else if us - b.top_at > 1_200_000 {
                    b.top = b.v.max(b.top - 0.6 * drop);
                }
                moved |= (b.v - was.0).abs() > 0.002 || (b.top - was.1).abs() > 0.002;
            }
            if p[0].max(p[1]) >= 0.985 && us.saturating_sub(*hot_at) > 2_000_000 {
                *hot_at = us;
                hot.push(k.clone());
            }
        }
        (moved, hot)
    }
    /// How far each bar and its mark reach, 0 to 1.
    pub fn get(&self, id: &str) -> [(f32, f32); 2] {
        self.bars.get(id).map_or([(0.0, 0.0); 2], |b| b.0.map(|b| (b.v, b.top)))
    }
    pub fn clear(&mut self) {
        self.bars.clear();
    }
}

/// Which of these can't be seen because something solid is on top. They're listed back to front, and `solid`
/// says whether a source's picture is there and has no see-through parts.
pub fn buried(quads: &[Quad], solid: impl Fn(&Quad) -> bool) -> Vec<bool> {
    let lids: Vec<bool> = quads
        .iter()
        .map(|q| {
            let l = &q.look;
            q.mask.is_none() && q.kind != "frame" && l.shape == Shape::Rect && l.soft <= 0.0 && l.rot == 0.0 && l.op >= 100.0 && !l.key && l.crop == [0.0; 4] && solid(q)
        })
        .collect();
    let inside = |a: [f32; 4], b: [f32; 4]| a[0] >= b[0] - 1e-6 && a[1] >= b[1] - 1e-6 && a[0] + a[2] <= b[0] + b[2] + 1e-6 && a[1] + a[3] <= b[1] + b[3] + 1e-6;
    (0..quads.len()).map(|i| (i + 1..quads.len()).any(|j| lids[j] && inside(quads[i].clip, quads[j].clip))).collect()
}

/// One way a camera can send its picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mode {
    pub w: u32,
    pub h: u32,
    pub fps: u32,
    /// How cheap it is to unpack: 2 is plain, 1 is JPEG, 0 is a video format.
    pub quick: u8,
}
/// The camera mode to use: the smallest one that still looks sharp at `need` pixels high, no faster than the
/// stream. It keeps the shape of the camera's 1080p picture, so nothing on screen moves.
pub fn camera(all: &[Mode], need: u32, fps: u32) -> Option<usize> {
    let ok = |m: &Mode| m.fps >= 24;
    let best = all.iter().filter(|m| ok(m)).max_by_key(|m| (-(m.h as i64 - 1080).abs(), m.fps.min(60), m.quick))?;
    let same = |m: &Mode| (m.w as f32 / m.h.max(1) as f32 - best.w as f32 / best.h.max(1) as f32).abs() < 0.02;
    let big = |m: &Mode| m.h as f32 >= need.clamp(360, 1080) as f32 * 0.95;
    let speed = |m: &Mode| if m.fps <= fps.max(24) { m.fps as i64 } else { 2 * fps as i64 - m.fps as i64 };
    all.iter().enumerate().filter(|(_, m)| ok(m) && same(m) && (big(m) || m.h == best.h) && m.h <= best.h.max(1080)).min_by_key(|(_, m)| (m.h, -speed(m), 255 - m.quick)).map(|x| x.0)
}

/// Steps back when the graphics card can't keep up: first the preview slows down, then it nearly stops.
/// The stream and the recording are never touched.
#[derive(Default)]
pub struct Ease {
    level: u8,
    bad: u8,
    good: u32,
}
impl Ease {
    /// Once a second: frames that didn't make it, out of how many. Returns the level, 0 to 2.
    pub fn step(&mut self, on: bool, lost: u64, of: u64) -> u8 {
        if !on {
            *self = Ease::default();
            return 0;
        }
        if lost * 50 > of.max(1) {
            (self.bad, self.good) = (self.bad + 1, 0);
            // Loading screens drop a few frames too, so it has to last.
            if self.bad >= 3 {
                (self.level, self.bad) = ((self.level + 1).min(2), 0);
            }
        } else {
            self.bad = 0;
            self.good += 1;
            if self.good >= 45 {
                (self.level, self.good) = (self.level.saturating_sub(1), 0);
            }
        }
        self.level
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::Look;
    fn peaks(l: f32, r: f32) -> HashMap<String, [f32; 2]> {
        [("mic".to_string(), [l, r])].into()
    }
    #[test]
    fn bars_jump_up_and_fall_steadily() {
        let mut m = Meters::default();
        assert_eq!(m.step(45_000, &peaks(0.0, 0.0), 54.0), (false, vec![]));
        assert!(m.step(90_000, &peaks(0.5, 0.1), 54.0).0);
        let [(a, top), (b, _)] = m.get("mic");
        assert!((a - loud(0.5)).abs() < 1e-6 && a == top && (b - loud(0.1)).abs() < 1e-6); // each side by itself
        assert!(m.step(190_000, &peaks(0.0, 0.0), 54.0).0);
        let b = m.get("mic")[0];
        assert!((a - b.0 - 0.1).abs() < 1e-4 && b.1 == top, "{b:?}"); // 5.4 dB in a tenth of a second, and the mark waits
        // Fewer updates end up in the same place.
        let run = |gaps: &[u64]| {
            let (mut m, mut t) = (Meters::default(), 45_000);
            m.step(t, &peaks(0.5, 0.5), 48.0);
            for g in gaps {
                t += g;
                m.step(t, &peaks(0.0, 0.0), 48.0);
            }
            m.get("mic")[1].0
        };
        assert!((run(&[200_000]) - run(&[20_000; 10])).abs() < 1e-4);
        // Silence ends with nothing to redraw.
        let mut last = true;
        for i in 0..300 {
            last = m.step(200_000 + i * 20_000, &peaks(0.0, 0.0), 48.0).0;
        }
        assert!(!last && m.get("mic") == [(0.0, 0.0); 2]);
    }
    #[test]
    fn too_loud_is_told_once() {
        let mut m = Meters::default();
        assert_eq!(m.step(3_000_000, &peaks(0.1, 1.0), 48.0).1, ["mic"]);
        assert!(m.step(3_045_000, &peaks(1.0, 1.0), 48.0).1.is_empty());
        assert_eq!(m.step(5_100_000, &peaks(1.0, 0.0), 48.0).1, ["mic"]);
    }
    fn quad(id: &str, r: [f32; 4]) -> Quad {
        Quad { source: id.into(), kind: "screen".into(), target: id.into(), hue: String::new(), rect: r, clip: r, look: Look::default(), mask: None }
    }
    #[test]
    fn only_what_nobody_can_see_is_buried() {
        let full = [0.0, 0.0, 1.0, 1.0];
        let mut q = vec![quad("under", [0.1, 0.1, 0.5, 0.5]), quad("game", full), quad("cam", [0.7, 0.7, 0.2, 0.2])];
        assert_eq!(buried(&q, |_| true), [true, false, false]);
        // The game isn't open yet, so what's under it shows.
        assert_eq!(buried(&q, |x| x.source != "game"), [false; 3]);
        for f in [|l: &mut Look| l.op = 90.0, |l: &mut Look| l.shape = Shape::Round, |l: &mut Look| l.key = true, |l: &mut Look| l.rot = 1.0, |l: &mut Look| l.soft = 2.0, |l: &mut Look| l.crop[0] = 5.0] {
            let mut p = q.clone();
            f(&mut p[1].look);
            assert_eq!(buried(&p, |_| true), [false; 3]);
        }
        q[1].clip = [0.2, 0.0, 0.8, 1.0];
        assert_eq!(buried(&q, |_| true), [false; 3]); // part of it sticks out
    }
    #[test]
    fn camera_is_as_big_as_it_needs_to_be() {
        let m = |w, h, fps, quick| Mode { w, h, fps, quick };
        let all = [m(1920, 1080, 30, 1), m(1920, 1080, 60, 1), m(1280, 720, 60, 1), m(1280, 720, 30, 2), m(960, 540, 30, 2), m(640, 480, 30, 2), m(640, 360, 30, 2), m(1920, 1080, 5, 2)];
        assert_eq!(camera(&all, 1080, 60), Some(1));
        assert_eq!(camera(&all, 1080, 30), Some(0));
        assert_eq!(camera(&all, 400, 60), Some(4)); // not the 4:3 one
        assert_eq!(camera(&all, 700, 60), Some(2));
        assert_eq!(camera(&all, 700, 30), Some(3));
        assert_eq!(camera(&all, 100, 30), Some(6));
        assert_eq!(camera(&all[7..], 100, 30), None);
        assert_eq!(camera(&[m(640, 480, 30, 2)], 1080, 60), Some(0));
        assert_eq!(camera(&[m(3840, 2160, 30, 1), m(1920, 1080, 30, 1)], 2160, 30), Some(1));
        assert_eq!(camera(&[], 100, 30), None);
    }
    #[test]
    fn steps_back_and_returns() {
        let mut e = Ease::default();
        assert_eq!([e.step(true, 5, 60), e.step(true, 5, 60), e.step(true, 0, 60), e.step(true, 5, 60)], [0; 4]); // a loading screen
        assert_eq!([e.step(true, 5, 60), e.step(true, 5, 60)], [0, 1]);
        for _ in 0..6 {
            e.step(true, 9, 60);
        }
        assert_eq!(e.step(true, 0, 60), 2);
        let l: Vec<u8> = (0..100).map(|_| e.step(true, 0, 60)).collect();
        assert_eq!((l[10], l[60], l[99]), (2, 1, 0));
        assert_eq!(e.step(false, 60, 60), 0);
    }
}
