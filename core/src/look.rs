//! How a source is dressed up: shape, border, glow, crop, colour and green screen. This works out
//! the numbers; `scene.hlsl` in the app draws them.
use serde::{Deserialize, Deserializer};

fn color<'de, D: Deserializer<'de>>(d: D) -> Result<[f32; 3], D::Error> {
    let s = String::deserialize(d)?;
    let n = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0xffffff);
    Ok([16, 8, 0].map(|b| (n >> b & 255) as f32 / 255.0))
}

#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    #[default]
    Rect,
    Round,
    Circle,
    Squircle,
    Hex,
}

/// Sizes are in pixels of a 1080p picture, so they look the same at any resolution.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Look {
    pub shape: Shape,
    /// Corner roundness, 0 to 100.
    pub r: f32,
    /// Percent cut from the left, top, right and bottom.
    pub crop: [f32; 4],
    pub fh: bool,
    pub fv: bool,
    /// Degrees.
    pub rot: f32,
    /// Opacity, percent.
    pub op: f32,
    /// Border width and colour.
    pub bw: f32,
    #[serde(deserialize_with = "color")]
    pub bc: [f32; 3],
    /// Glow or shadow: size, strength (percent), offset, colour.
    pub gs: f32,
    pub ga: f32,
    pub ox: f32,
    pub oy: f32,
    #[serde(deserialize_with = "color")]
    pub gc: [f32; 3],
    /// Fades the edge out over this many pixels.
    pub soft: f32,
    /// Brightness -100..100, contrast and saturation 0..200, hue in degrees.
    pub br: f32,
    pub co: f32,
    pub sa: f32,
    pub hu: f32,
    /// Green screen: on, colour, how much to remove, soft edge, spill.
    pub key: bool,
    #[serde(deserialize_with = "color")]
    pub kc: [f32; 3],
    pub ks: f32,
    pub kf: f32,
    pub kp: f32,
}
impl Default for Look {
    fn default() -> Self {
        let w = [1.0; 3];
        Look { shape: Shape::Rect, r: 0.0, crop: [0.0; 4], fh: false, fv: false, rot: 0.0, op: 100.0, bw: 0.0, bc: w, gs: 0.0, ga: 0.0, ox: 0.0, oy: 0.0, gc: w, soft: 0.0, br: 0.0, co: 100.0, sa: 100.0, hu: 0.0, key: false, kc: [0.0, 1.0, 0.0], ks: 40.0, kf: 20.0, kp: 30.0 }
    }
}

/// A rounded scene that this picture sits inside.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mask {
    pub rect: [f32; 4],
    pub shape: Shape,
    pub r: f32,
}

/// The shader's settings, in the order `scene.hlsl` lists them.
pub type Consts = [[f32; 4]; 14];

/// A plain picture or colour. `rect` is 0..1 of the output.
pub fn plain(size: (f32, f32), rect: [f32; 4], uv: [f32; 4], tint: [f32; 4], mode: [f32; 3]) -> Consts {
    let mut c = [[0.0; 4]; 14];
    let (w, h) = (rect[2] * size.0 / 2.0, rect[3] * size.1 / 2.0);
    c[0] = [rect[0] * size.0 + w, rect[1] * size.1 + h, w, h];
    c[1] = [size.0, size.1, 0.0, 1.0];
    c[2] = uv;
    c[3] = tint;
    c[4] = [mode[0], mode[1], mode[2], 0.0];
    c[9] = [0.0, 1.0, 1.0, 0.0];
    c
}

fn corner(shape: Shape, r: f32, w: f32, h: f32) -> f32 {
    match shape {
        Shape::Round => r.clamp(0.0, 100.0) / 100.0 * w.min(h),
        Shape::Circle => w.min(h),
        _ => 0.0,
    }
}
fn kind(s: Shape) -> f32 {
    match s {
        Shape::Rect => 0.0,
        Shape::Round | Shape::Circle => 1.0,
        Shape::Squircle => 2.0,
        Shape::Hex => 3.0,
    }
}

impl Look {
    fn is_plain(&self) -> bool {
        self.shape == Shape::Rect && self.bw <= 0.0 && (self.gs <= 0.0 || self.ga <= 0.0) && self.soft <= 0.0
    }
    /// The box this fills, 0..1 of the output. `ar` is the picture's width over height (None for
    /// a colour). Pictures that fill are cut to the box; the rest are shown whole.
    fn fit(&self, size: (f32, f32), rect: [f32; 4], ar: Option<f32>, fill: bool) -> ([f32; 4], [f32; 4]) {
        let [l, t, r, b] = self.crop.map(|c| c.clamp(0.0, 90.0) / 100.0);
        let (cw, ch) = ((1.0 - l - r).max(0.05), (1.0 - t - b).max(0.05));
        let (mut w, mut h) = (rect[2] * size.0, rect[3] * size.1);
        let (x, y) = (rect[0] * size.0 + w / 2.0, rect[1] * size.1 + h / 2.0);
        let ar = ar.map(|a| a * cw / ch);
        if self.shape == Shape::Circle || self.shape == Shape::Hex {
            (w, h) = (w.min(h), w.min(h));
        }
        let mut uv = [l, t, cw, ch];
        if let Some(a) = ar {
            let bx = w / h.max(0.001);
            if fill || matches!(self.shape, Shape::Circle | Shape::Hex) {
                if a > bx {
                    let k = bx / a;
                    (uv[0], uv[2]) = (l + cw * (1.0 - k) / 2.0, cw * k);
                } else {
                    let k = a / bx;
                    (uv[1], uv[3]) = (t + ch * (1.0 - k) / 2.0, ch * k);
                }
            } else if a > bx {
                h = w / a;
            } else {
                w = h * a;
            }
        }
        if self.fh {
            (uv[0], uv[2]) = (uv[0] + uv[2], -uv[2]);
        }
        if self.fv {
            (uv[1], uv[3]) = (uv[1] + uv[3], -uv[3]);
        }
        ([(x - w / 2.0) / size.0, (y - h / 2.0) / size.1, w / size.0, h / size.1], uv)
    }

    /// `solid` is a plain colour; otherwise `pic` is (width over height, opaque, premultiplied).
    /// `frame` draws only the border and glow.
    pub fn consts(&self, size: (f32, f32), rect: [f32; 4], solid: Option<[f32; 4]>, pic: Option<(f32, bool, bool)>, frame: bool, mask: Option<Mask>) -> Consts {
        let fill = pic.is_none_or(|p| p.1);
        let (rect, uv) = self.fit(size, rect, pic.map(|p| p.0), fill);
        let tint = solid.unwrap_or([0.0, 0.0, 0.0, 1.0]);
        let mode = [solid.is_some() as u8 as f32, pic.is_some_and(|p| p.1) as u8 as f32, pic.is_some_and(|p| p.2) as u8 as f32];
        let mut c = plain(size, rect, uv, tint, mode);
        c[3][3] *= self.op.clamp(0.0, 100.0) / 100.0;
        let (px, [_, _, w, h]) = (size.0.min(size.1) / 1080.0, c[0]);
        let a = self.rot.to_radians();
        (c[1][2], c[1][3]) = (a.sin(), a.cos());
        // Straight edges stay sharp on their own; turned ones need the soft edge a shape gives.
        if !self.is_plain() || self.rot != 0.0 || frame {
            c[4][3] = 1.0;
            c[5] = [kind(self.shape), corner(self.shape, self.r, w, h), self.bw.max(0.0) * px, self.soft.max(0.0) * px];
            c[6] = [self.bc[0], self.bc[1], self.bc[2], 1.0];
            let g = self.gs > 0.0 && self.ga > 0.0;
            if g {
                c[7] = [self.gc[0], self.gc[1], self.gc[2], self.ga.min(100.0) / 100.0];
                c[8] = [self.ox * px, self.oy * px, self.gs * px, 0.0];
            }
            c[8][3] = 1.0 + if g { self.gs * px + (self.ox.abs().max(self.oy.abs())) * px } else { 0.0 };
        }
        c[9] = [self.br / 200.0, (self.co / 100.0).max(0.0), (self.sa / 100.0).max(0.0), self.hu.to_radians()];
        if self.key {
            c[10] = [self.kc[0], self.kc[1], self.kc[2], self.ks.max(0.0) / 200.0];
            c[11] = [self.kf.max(0.0) / 200.0, self.kp.max(0.0) / 200.0, 1.0, 0.0];
        }
        c[11][3] = frame as u8 as f32;
        if let Some(m) = mask {
            let k = plain(size, m.rect, [0.0; 4], [0.0; 4], [0.0; 3])[0];
            c[12] = k;
            c[13] = [kind(m.shape), corner(m.shape, m.r, k[2], k[3]), 1.0, 0.0];
        }
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const S: (f32, f32) = (1920.0, 1080.0);
    #[test]
    fn defaults_change_nothing() {
        let l: Look = serde_json::from_str("{}").unwrap();
        let c = l.consts(S, [0.25, 0.25, 0.5, 0.5], None, Some((16.0 / 9.0, true, false)), false, None);
        assert_eq!((c[0], c[4][3]), ([960.0, 540.0, 480.0, 270.0], 0.0));
        assert!((c[2][2] - 1.0).abs() < 1e-5 && (c[2][3] - 1.0).abs() < 1e-5);
        assert_eq!((c[9], c[3][3]), ([0.0, 1.0, 1.0, 0.0], 1.0));
    }
    #[test]
    fn circles_crops_and_flips() {
        let l: Look = serde_json::from_str(r##"{"shape":"circle","bw":8,"bc":"#ff0000","fh":true,"gs":40,"ga":80,"rot":90}"##).unwrap();
        let c = l.consts((960.0, 540.0), [0.5, 0.0, 0.25, 0.5], None, Some((16.0 / 9.0, true, false)), false, None);
        assert_eq!((c[0][2], c[0][3], c[5][1]), (120.0, 120.0, 120.0)); // a real circle, the short side wide
        assert_eq!((c[5][2], c[6][0], c[6][1]), (4.0, 1.0, 0.0)); // half size at half resolution
        assert!((c[2][2] + 9.0 / 16.0).abs() < 1e-5 && c[2][0] > 0.7); // mirrored, sides cut
        assert!((c[1][2] - 1.0).abs() < 1e-6 && c[8][3] > 20.0);
        let l: Look = serde_json::from_str(r#"{"crop":[50,0,0,0]}"#).unwrap();
        let c = l.consts(S, [0.0, 0.0, 1.0, 1.0], None, Some((32.0 / 9.0, true, false)), false, None);
        assert!((c[2][0] - 0.5).abs() < 1e-5 && (c[2][2] - 0.5).abs() < 1e-5);
    }
}
