//! Lowers the bitrate when the upload falls behind, and brings it back slowly.

/// Waiting to send this much means the upload can't keep up.
const LATE_MS: u64 = 1500;
const FINE_MS: u64 = 400;
/// Steady for this long before trying a higher bitrate.
const CALM_S: u32 = 20;

#[derive(Debug)]
pub struct Adapt {
    now: u32,
    calm: u32,
    wait: u32,
}

impl Default for Adapt {
    fn default() -> Self {
        Adapt { now: 100, calm: 0, wait: 0 }
    }
}

impl Adapt {
    /// Call once a second. Returns the percentage of the chosen bitrate to use. `delay_s` is how far
    /// behind live viewers are: a change only reaches the upload after that long.
    pub fn step(&mut self, behind_ms: u64, delay_s: u32) -> u32 {
        self.wait = self.wait.saturating_sub(1);
        if behind_ms > LATE_MS {
            self.calm = 0;
            if self.wait == 0 && self.now > 25 {
                self.now = (self.now * 7 / 10).max(25);
                self.wait = 5 + delay_s;
            }
        } else if behind_ms < FINE_MS {
            self.calm += 1;
            if self.now < 100 && self.wait == 0 && self.calm >= CALM_S {
                self.now = (self.now + 10).min(100);
                (self.calm, self.wait) = (0, delay_s);
            }
        }
        self.now
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drops_fast_and_recovers_slowly() {
        let mut a = Adapt::default();
        assert_eq!((a.step(0, 0), a.step(1000, 0)), (100, 100));
        assert_eq!(a.step(2000, 0), 70);
        assert_eq!(a.step(3000, 0), 70); // gives the first drop time to help
        for _ in 0..4 { a.step(3000, 0); }
        assert_eq!(a.now, 49);
        for _ in 0..40 { a.step(9000, 0); }
        assert_eq!(a.now, 25); // never lower than a quarter
        for _ in 0..19 { a.step(0, 0); }
        assert_eq!(a.now, 25);
        a.step(0, 0);
        assert_eq!(a.now, 35);
        for _ in 0..400 { a.step(0, 0); }
        assert_eq!(a.now, 100);
    }
}
