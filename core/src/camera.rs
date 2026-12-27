//! The memory Orbyte and its virtual camera share, and the picture formats cameras use. The camera
//! runs inside other programs (Discord, Zoom, a browser), so this file has no dependencies, and
//! nothing read from the shared memory is trusted.
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::*, fence};

/// Name of the shared memory. "Local" keeps it to the person signed in.
pub const NAME: &str = "Local\\OrbyteCameraFrames1";
pub const MAX_W: usize = 1920;
pub const MAX_H: usize = 1080;
const SLOT: usize = MAX_W * MAX_H * 3 / 2;
const SLOTS: usize = 3;
const HEAD: usize = 64;
pub const BYTES: usize = HEAD + SLOT * SLOTS;
const MAGIC: u32 = 0x3143_424f;
/// Without a new picture for this long, the camera shows its waiting picture.
const STALE_MS: u64 = 1500;

#[repr(C)]
struct Head {
    magic: AtomicU32,
    /// Width in the high half, height in the low half.
    size: AtomicU32,
    latest: AtomicU32,
    /// Odd while a slot is being written.
    seq: [AtomicU32; SLOTS],
    at_ms: AtomicU64,
}

pub struct Shared(*mut u8);
unsafe impl Send for Shared {}
unsafe impl Sync for Shared {}

impl Shared {
    /// # Safety
    /// `p` points at `BYTES` bytes, aligned to 8, valid for as long as this exists.
    pub unsafe fn over(p: *mut u8) -> Shared {
        Shared(p)
    }
    fn head(&self) -> &Head {
        unsafe { &*(self.0 as *const Head) }
    }
    fn slot(&self, i: usize) -> *mut u8 {
        unsafe { self.0.add(HEAD + SLOT * i) }
    }
    /// Publish one picture (BGRA rows `pitch` bytes apart). `now` is the system's uptime clock.
    pub fn write(&self, bgra: &[u8], pitch: usize, w: usize, h: usize, now: u64) {
        let (w, h) = (w.min(MAX_W) & !1, h.min(MAX_H) & !1);
        let hd = self.head();
        let i = (hd.latest.load(Relaxed) as usize + 1) % SLOTS;
        hd.seq[i].fetch_or(1, AcqRel);
        fence(SeqCst);
        to_nv12(bgra, pitch, w, h, unsafe { std::slice::from_raw_parts_mut(self.slot(i), w * h * 3 / 2) });
        hd.seq[i].store(hd.seq[i].load(Relaxed).wrapping_add(1) & !1, Release);
        hd.size.store((w << 16 | h) as u32, Release);
        hd.at_ms.store(now, Release);
        hd.latest.store(i as u32, Release);
        hd.magic.store(MAGIC, Release);
    }
    /// Copy the newest picture into `out` (NV12, `w` by `h`), resized if needed. False when Orbyte
    /// isn't sending any.
    pub fn read(&self, out: &mut [u8], w: usize, h: usize, now: u64) -> bool {
        let hd = self.head();
        if hd.magic.load(Acquire) != MAGIC || now.saturating_sub(hd.at_ms.load(Acquire)) > STALE_MS {
            return false;
        }
        for _ in 0..3 {
            let (s, i) = (hd.size.load(Acquire) as usize, hd.latest.load(Acquire) as usize);
            let (sw, sh) = (s >> 16, s & 0xffff);
            if i >= SLOTS || sw < 2 || sh < 2 || sw > MAX_W || sh > MAX_H || sw % 2 + sh % 2 > 0 {
                return false;
            }
            let q = hd.seq[i].load(Acquire);
            if q & 1 == 1 {
                continue;
            }
            resize(unsafe { std::slice::from_raw_parts(self.slot(i), sw * sh * 3 / 2) }, sw, sh, out, w, h);
            fence(SeqCst);
            if hd.seq[i].load(Acquire) == q {
                return true;
            }
        }
        true // a torn picture for one frame beats a flash of the waiting picture
    }
}

/// BGRA to NV12: BT.709, limited range.
pub fn to_nv12(src: &[u8], pitch: usize, w: usize, h: usize, out: &mut [u8]) {
    let (luma, chroma) = out.split_at_mut(w * h);
    for y in 0..h {
        let row = &src[y * pitch..y * pitch + w * 4];
        for (p, o) in row.chunks_exact(4).zip(&mut luma[y * w..(y + 1) * w]) {
            let (b, g, r) = (p[0] as i32, p[1] as i32, p[2] as i32);
            *o = ((47 * r + 157 * g + 16 * b + 128 >> 8) + 16) as u8;
        }
        if y % 2 == 0 {
            for (p, o) in row.chunks_exact(8).zip(chroma[y / 2 * w..(y / 2 + 1) * w].chunks_exact_mut(2)) {
                let two = |i: usize| p[i] as i32 + p[i + 4] as i32;
                let (b, g, r) = (two(0), two(1), two(2));
                o[0] = ((-26 * r - 86 * g + 112 * b + 256 >> 9) + 128) as u8;
                o[1] = ((112 * r - 102 * g - 10 * b + 256 >> 9) + 128) as u8;
            }
        }
    }
}

fn resize(src: &[u8], sw: usize, sh: usize, out: &mut [u8], w: usize, h: usize) {
    if (sw, sh) == (w, h) {
        return out[..w * h * 3 / 2].copy_from_slice(src);
    }
    for y in 0..h {
        let from = &src[y * sh / h * sw..];
        for x in 0..w {
            out[y * w + x] = from[x * sw / w];
        }
    }
    for y in 0..h / 2 {
        let from = &src[sw * sh + y * (sh / 2) / (h / 2) * sw..];
        let to = &mut out[w * h + y * w..];
        for x in 0..w / 2 {
            let s = x * (sw / 2) / (w / 2) * 2;
            (to[x * 2], to[x * 2 + 1]) = (from[s], from[s + 1]);
        }
    }
}

pub fn nv12_to_yuy2(src: &[u8], w: usize, h: usize, out: &mut [u8]) {
    for y in 0..h {
        let (l, c) = (&src[y * w..(y + 1) * w], &src[w * h + y / 2 * w..]);
        for (x, o) in out[y * w * 2..(y + 1) * w * 2].chunks_exact_mut(4).enumerate() {
            o.copy_from_slice(&[l[x * 2], c[x * 2], l[x * 2 + 1], c[x * 2 + 1]]);
        }
    }
}

/// Shown while Orbyte isn't sending: dark, with a slow ring so it's clear the camera works.
pub fn waiting(out: &mut [u8], w: usize, h: usize, frame: u64) {
    out[..w * h].fill(22);
    for c in out[w * h..w * h * 3 / 2].chunks_exact_mut(2) {
        c.copy_from_slice(&[134, 125]);
    }
    let (r, cx, cy) = (h as f32 / 9.0, w as f32 / 2.0, h as f32 / 2.0);
    let turn = frame as f32 / 45.0;
    for y in (cy - r * 1.2) as usize..(cy + r * 1.2) as usize {
        for x in (cx - r * 1.2) as usize..(cx + r * 1.2) as usize {
            let (dx, dy) = (x as f32 - cx, y as f32 - cy);
            let d = ((dx * dx + dy * dy).sqrt() - r).abs();
            if d < r / 9.0 {
                let a = (dy.atan2(dx) / std::f32::consts::TAU - turn).rem_euclid(1.0);
                out[y * w + x] = 40 + (a * 130.0) as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn near(a: u8, b: i32) -> bool {
        (a as i32 - b).abs() <= 2
    }
    #[test]
    fn colours_come_out_right() {
        // BT.709 limited range values for blue, green, red, white
        for (p, y, u, v) in [([255, 0, 0, 255], 32, 240, 118), ([0, 255, 0, 255], 173, 42, 26), ([0, 0, 255, 255], 63, 102, 240), ([255, 255, 255, 255], 235, 128, 128)] {
            let mut o = [0; 6];
            to_nv12(&p.repeat(4), 8, 2, 2, &mut o);
            assert!(near(o[0], y) && near(o[4], u) && near(o[5], v), "{p:?} {o:?}");
        }
    }
    #[test]
    fn shares_pictures_and_survives_bad_memory() {
        let mut mem = vec![0u64; BYTES.div_ceil(8)];
        let s = unsafe { Shared::over(mem.as_mut_ptr() as _) };
        let mut out = vec![0; 640 * 360 * 3 / 2];
        assert!(!s.read(&mut out, 640, 360, 10));
        // left half white, right half black, in rows with padding
        let (w, h, pitch) = (1280, 720, 1280 * 4 + 64);
        let mut b = vec![0u8; pitch * h];
        for y in 0..h {
            b[y * pitch..y * pitch + w * 2].fill(255);
        }
        for _ in 0..5 {
            s.write(&b, pitch, w, h, 1000);
        }
        assert!(s.read(&mut out, 640, 360, 1100));
        assert_eq!((out[180 * 640 + 100], out[180 * 640 + 500]), (235, 16));
        let mut y2 = vec![0; 640 * 360 * 2];
        nv12_to_yuy2(&out, 640, 360, &mut y2);
        assert_eq!(y2[180 * 1280 + 200..][..4], [235, 128, 235, 128]);
        assert!(!s.read(&mut out, 640, 360, 9000), "old pictures aren't shown");
        s.head().size.store(u32::MAX, Relaxed);
        assert!(!s.read(&mut out, 640, 360, 1100));
        s.head().size.store((1280 << 16) | 720, Relaxed);
        s.head().latest.store(77, Relaxed);
        assert!(!s.read(&mut out, 640, 360, 1100));
        waiting(&mut out, 640, 360, 9);
    }
}
