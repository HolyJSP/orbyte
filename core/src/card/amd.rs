//! AMF, AMD's encoder.
use super::amd_api::*;
use super::{Card, Effort, Ptr, Took, Want};
use crate::codec::Codec;
use std::ffi::c_void;
use std::mem::zeroed;
use std::time::{Duration, Instant};

/// Version 1.5.3 of AMD's interface, which this is written for.
pub const VERSION: u64 = 1 << 48 | 5 << 32 | 3 << 16;
pub type Init = unsafe extern "C" fn(u64, *mut *mut AMFFactory) -> AMF_RESULT;

const BUFFER: AMFGuid = AMFGuid { data1: 0xb04b7248, data2: 0xb6f0, data3: 0x4321, data41: 0xb6, data42: 0x91, data43: 0xba, data44: 0xa4, data45: 0x74, data46: 0x0f, data47: 0x9f, data48: 0xcb };

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
#[derive(Clone, Copy)]
enum Val {
    B(bool),
    I(i64),
    Size(u32, u32),
    Rate(u32),
}
use Val::*;
impl Val {
    fn variant(self) -> AMFVariantStruct {
        unsafe {
            let mut v: AMFVariantStruct = zeroed();
            match self {
                B(b) => (v.type_, v.__bindgen_anon_1.boolValue) = (AMF_VARIANT_BOOL, b as u8),
                I(i) => (v.type_, v.__bindgen_anon_1.int64Value) = (AMF_VARIANT_INT64, i),
                Size(w, h) => (v.type_, v.__bindgen_anon_1.sizeValue) = (AMF_VARIANT_SIZE, AMFSize { width: w as i32, height: h as i32 }),
                Rate(n) => (v.type_, v.__bindgen_anon_1.rateValue) = (AMF_VARIANT_RATE, AMFRate { num: n, den: 1 }),
            }
            v
        }
    }
}

macro_rules! amf {
    ($o:expr, $f:ident $(, $a:expr)*) => {{
        let o = $o;
        ((*(*o).pVtbl).$f.expect(stringify!($f)))(o $(, $a)*)
    }};
}

pub struct Amd {
    context: Ptr,
    enc: Ptr,
    textures: Vec<Ptr>,
    /// Which texture holds the picture for each moment still being made.
    inside: Vec<(u64, usize)>,
    codec: Codec,
    step: u64,
    kbps: u32,
    bframes: u32,
    header: Vec<u8>,
    /// Pictures that came out while making room for a new one.
    early: Vec<(u64, Vec<u8>)>,
    over: bool,
}

fn ok(r: AMF_RESULT, what: &str) -> Result<(), String> {
    if r == AMF_OK { Ok(()) } else { Err(format!("{what} gave {r}")) }
}

/// The settings by name, in the order they're set. The first is the only one every driver must know.
fn settings(w: &Want) -> Vec<(&'static str, Val)> {
    let (rate, gop) = (w.kbps as i64 * 1000, (w.fps * w.key_secs) as i64);
    let load = w.w as u64 * w.h as u64 * w.fps as u64;
    let nice = w.effort != Effort::Light;
    // 0 quickest to 2 best. Big pictures take a quicker one, so the encoder keeps up.
    let level = (w.effort as usize).saturating_sub((load > 2560 * 1440 * 60) as usize);
    match w.codec {
        Codec::H264 => vec![
            ("Usage", I(0)), // made for quality, not for the shortest delay
            ("FrameSize", Size(w.w, w.h)),
            ("FrameRate", Rate(w.fps)),
            ("Profile", I(100)),
            ("ProfileLevel", I(if load <= 1920 * 1088 * 60 { 42 } else if load <= 2560 * 1440 * 60 { 51 } else { 52 })),
            ("QualityPreset", I([1, 0, 2][level])),
            ("RateControlMethod", I(1)), // constant bitrate
            ("TargetBitrate", I(rate)),
            ("PeakBitrate", I(rate)),
            ("VBVBufferSize", I(rate)),
            ("EnforceHRD", B(true)),
            ("FillerDataEnable", B(false)),
            ("RateControlSkipFrameEnable", B(false)),
            ("EnableVBAQ", B(nice)),
            ("HighMotionQualityBoostEnable", B(nice)),
            ("RateControlPreanalysisEnable", I((w.effort == Effort::Best) as i64)),
            ("DeBlockingFilter", B(true)),
            ("IDRPeriod", I(gop)),
            ("HeaderInsertionSpacing", I(gop)),
            ("LowLatencyInternal", B(false)),
            ("FullRangeColor", B(false)),
            ("OutColorProfile", I(1)),
            ("OutColorTransferChar", I(1)),
            ("OutColorPrimaries", I(1)),
        ],
        Codec::Hevc => vec![
            ("HevcUsage", I(0)),
            ("HevcFrameSize", Size(w.w, w.h)),
            ("HevcFrameRate", Rate(w.fps)),
            ("HevcProfile", I(1)),
            ("HevcTier", I(0)),
            ("HevcProfileLevel", I(if load <= 1920 * 1088 * 60 { 123 } else if load <= 3840 * 2160 * 60 { 153 } else { 156 })),
            ("HevcQualityPreset", I([10, 5, 0][level])),
            ("HevcRateControlMethod", I(3)),
            ("HevcTargetBitrate", I(rate)),
            ("HevcPeakBitrate", I(rate)),
            ("HevcVBVBufferSize", I(rate)),
            ("HevcEnforceHRD", B(true)),
            ("HevcFillerDataEnable", B(false)),
            ("HevcRateControlSkipFrameEnable", B(false)),
            ("HevcEnableVBAQ", B(nice)),
            ("HevcHighMotionQualityBoostEnable", B(nice)),
            ("HevcRateControlPreAnalysisEnable", B(w.effort == Effort::Best)),
            ("HevcGOPSPerIDR", I(1)),
            ("HevcGOPSize", I(gop)),
            ("HevcHeaderInsertionMode", I(2)), // with every keyframe
            ("HevcNominalRange", I(0)),
            ("HevcOutColorProfile", I(1)),
            ("HevcOutColorTransferChar", I(1)),
            ("HevcOutColorPrimaries", I(1)),
        ],
        Codec::Av1 => vec![
            ("Av1Usage", I(0)),
            ("Av1FrameSize", Size(w.w, w.h)),
            ("Av1FrameRate", Rate(w.fps)),
            ("Av1AlignmentMode", I(3)), // any size, not only ones that divide by 64 and 16
            ("Av1EncodingLatencyMode", I(0)),
            ("Av1QualityPreset", I([100, 70, 30][level])),
            ("Av1RateControlMethod", I(3)),
            ("Av1TargetBitrate", I(rate)),
            ("Av1PeakBitrate", I(rate)),
            ("Av1VBVBufferSize", I(rate)),
            ("Av1EnforceHRD", B(true)),
            ("Av1FillerData", B(false)),
            ("Av1AQMode", I(nice as i64)),
            ("Av1HighMotionQualityBoost", B(nice)),
            ("Av1RateControlPreEncode", B(w.effort == Effort::Best)),
            ("Av1GOPSize", I(gop)),
            ("Av1HeaderInsertionMode", I(2)),
            ("Av1OutputColorProfile", I(1)),
            ("Av1OutputColorTransferChar", I(1)),
            ("Av1OutputColorPrimaries", I(1)),
        ],
    }
}

impl Amd {
    fn set(&self, name: &str, v: Val) -> AMF_RESULT {
        let n = wide(name);
        unsafe { amf!(self.enc.0 as *mut AMFComponent, SetProperty, n.as_ptr(), v.variant()) }
    }

    /// `version` is the driver's own, from `AMFQueryVersion`. `device` is the Direct3D device, and `textures`
    /// are NV12 pictures of the right size made on it.
    ///
    /// # Safety
    /// `init` must be the driver's `AMFInit`, and the pointers must outlive this.
    pub unsafe fn open(init: Init, version: u64, device: *mut c_void, textures: &[*mut c_void], w: Want) -> Result<Amd, String> {
        unsafe {
            let mut factory: *mut AMFFactory = std::ptr::null_mut();
            ok(init(version.min(VERSION), &mut factory), "AMFInit")?;
            let nobody = || Ptr(std::ptr::null_mut());
            let mut s = Amd { context: nobody(), enc: nobody(), textures: textures.iter().map(|t| Ptr(*t)).collect(), inside: vec![], codec: w.codec, step: 1_000_000 / w.fps as u64, kbps: w.kbps, bframes: 0, header: vec![], early: vec![], over: false };
            let mut c: *mut AMFContext = std::ptr::null_mut();
            ok(amf!(factory, CreateContext, &mut c), "CreateContext")?;
            s.context = Ptr(c as _);
            ok(amf!(c, InitDX11, device, AMF_DX11_0), "InitDX11")?;
            let name = wide(match w.codec {
                Codec::H264 => "AMFVideoEncoderVCE_AVC",
                Codec::Hevc => "AMFVideoEncoderHW_HEVC",
                Codec::Av1 => "AMFVideoEncoderHW_AV1",
            });
            let mut e: *mut AMFComponent = std::ptr::null_mut();
            ok(amf!(factory, CreateComponent, c, name.as_ptr(), &mut e), "CreateComponent")?;
            s.enc = Ptr(e as _);
            let all = settings(&w);
            ok(s.set(all[0].0, all[0].1), all[0].0)?;
            for (n, v) in &all[1..] {
                s.set(n, *v); // older cards don't know them all
            }
            if w.codec == Codec::H264 {
                // Only some cards make B-frames. The others say so here.
                let on = w.bframes > 0 && s.set("MaxConsecutiveBPictures", I(w.bframes as i64)) == AMF_OK && s.set("BPicturesPattern", I(w.bframes as i64)) == AMF_OK;
                if on {
                    s.bframes = w.bframes;
                } else {
                    s.set("BPicturesPattern", I(0));
                }
            }
            ok(amf!(e, Init, AMF_SURFACE_NV12, w.w as i32, w.h as i32), "Init")?;
            s.header = s.extra();
            Ok(s)
        }
    }

    fn extra(&self) -> Vec<u8> {
        let n = wide(match self.codec {
            Codec::H264 => "ExtraData",
            Codec::Hevc => "HevcExtraData",
            Codec::Av1 => "Av1ExtraData",
        });
        unsafe {
            let mut v: AMFVariantStruct = zeroed();
            if amf!(self.enc.0 as *mut AMFComponent, GetProperty, n.as_ptr(), &mut v) != AMF_OK || v.type_ != AMF_VARIANT_INTERFACE || v.__bindgen_anon_1.pInterface.is_null() {
                return vec![];
            }
            let i = v.__bindgen_anon_1.pInterface;
            let d = bytes(i as _);
            amf!(i, Release);
            d
        }
    }

    /// One finished picture, if there is one. The second is whether the end was reached.
    fn pull(&mut self) -> Result<(Option<(u64, Vec<u8>)>, bool), String> {
        unsafe {
            let mut d: *mut AMFData = std::ptr::null_mut();
            let r = amf!(self.enc.0 as *mut AMFComponent, QueryOutput, &mut d);
            if !d.is_null() {
                let us = amf!(d, GetPts).max(0) as u64 / 10;
                let b = bytes(d as _);
                amf!(d, Release);
                return Ok((Some((us, b)), false));
            }
            match r {
                AMF_OK | AMF_REPEAT | AMF_NEED_MORE_INPUT => Ok((None, false)),
                AMF_EOF => Ok((None, true)),
                r => Err(format!("QueryOutput gave {r}")),
            }
        }
    }
}

/// What's in a buffer. The object stays the caller's.
unsafe fn bytes(o: *mut AMFInterface) -> Vec<u8> {
    unsafe {
        let mut b: *mut c_void = std::ptr::null_mut();
        if amf!(o, QueryInterface, &BUFFER, &mut b) != AMF_OK || b.is_null() {
            return vec![];
        }
        let b = b as *mut AMFBuffer;
        let (p, n) = (amf!(b, GetNative) as *const u8, amf!(b, GetSize) as usize);
        let d = if p.is_null() { vec![] } else { std::slice::from_raw_parts(p, n).to_vec() };
        amf!(b, Release);
        d
    }
}

impl Card for Amd {
    fn bframes(&self) -> u32 {
        self.bframes
    }
    fn header(&self) -> Vec<u8> {
        self.header.clone()
    }
    fn send(&mut self, slot: usize, us: u64, key: bool, kbps: u32) -> Result<(), String> {
        if kbps != self.kbps {
            self.kbps = kbps;
            let names = match self.codec {
                Codec::H264 => ["TargetBitrate", "PeakBitrate", "VBVBufferSize"],
                Codec::Hevc => ["HevcTargetBitrate", "HevcPeakBitrate", "HevcVBVBufferSize"],
                Codec::Av1 => ["Av1TargetBitrate", "Av1PeakBitrate", "Av1VBVBufferSize"],
            };
            for n in names {
                self.set(n, I(kbps as i64 * 1000));
            }
        }
        unsafe {
            let mut f: *mut AMFSurface = std::ptr::null_mut();
            ok(amf!(self.context.0 as *mut AMFContext, CreateSurfaceFromDX11Native, self.textures[slot].0, &mut f, std::ptr::null_mut()), "CreateSurfaceFromDX11Native")?;
            amf!(f, SetPts, us as i64 * 10);
            if key {
                let l: &[(&str, Val)] = match self.codec {
                    Codec::H264 => &[("ForcePictureType", I(2)), ("InsertSPS", B(true)), ("InsertPPS", B(true))],
                    Codec::Hevc => &[("HevcForcePictureType", I(2)), ("HevcInsertHeader", B(true))],
                    Codec::Av1 => &[("Av1ForceFrameType", I(1)), ("Av1ForceInsertSequenceHeader", B(true))],
                };
                for (n, v) in l {
                    let n = wide(n);
                    amf!(f, SetProperty, n.as_ptr(), v.variant());
                }
            }
            let until = Instant::now() + Duration::from_secs(1);
            let r = loop {
                match amf!(self.enc.0 as *mut AMFComponent, SubmitInput, f as *mut AMFData) {
                    AMF_INPUT_FULL if Instant::now() < until => {
                        // It takes nothing new until something finished is taken out.
                        match self.pull() {
                            Ok((Some(x), _)) => self.early.push(x),
                            Ok(_) => std::thread::sleep(Duration::from_millis(1)),
                            Err(e) => break Err(e),
                        }
                    }
                    AMF_OK | AMF_NEED_MORE_INPUT => break Ok(()),
                    r => break Err(format!("SubmitInput gave {r}")),
                }
            };
            amf!(f, Release);
            r?;
        }
        self.inside.push((us, slot));
        Ok(())
    }
    fn take(&mut self, _: bool) -> Result<Took, String> {
        let got = if self.early.is_empty() { self.pull()? } else { (Some(self.early.remove(0)), false) };
        let Some((us, d)) = got.0 else {
            return Ok(if got.1 || self.inside.is_empty() { Took::Over } else { Took::Later });
        };
        // The one that matches. Its time may have been rounded on the way.
        let i = self.inside.iter().enumerate().min_by_key(|(_, x)| x.0.abs_diff(us)).map(|x| x.0);
        let Some((us, slot)) = i.map(|i| self.inside.remove(i)) else { return Err("a picture came out that never went in".into()) };
        // A picture the encoder dropped never comes out, so its texture is taken back once it's long overdue.
        if self.inside.first().is_some_and(|x| x.0 + self.step * 6 < us) {
            let (at, lost) = self.inside.remove(0);
            self.early.push((us, d));
            self.inside.insert(0, (us, slot));
            return Ok(Took::Frame(at, lost, vec![]));
        }
        Ok(Took::Frame(us, slot, d))
    }
    fn finish(&mut self) -> Result<(), String> {
        if !std::mem::replace(&mut self.over, true) && !self.enc.0.is_null() {
            ok(unsafe { amf!(self.enc.0 as *mut AMFComponent, Drain) }, "Drain")?;
        }
        Ok(())
    }
}

impl Drop for Amd {
    fn drop(&mut self) {
        unsafe {
            if !self.enc.0.is_null() {
                let e = self.enc.0 as *mut AMFComponent;
                amf!(e, Terminate);
                amf!(e, Release);
            }
            if !self.context.0.is_null() {
                let c = self.context.0 as *mut AMFContext;
                amf!(c, Terminate);
                amf!(c, Release);
            }
        }
    }
}
