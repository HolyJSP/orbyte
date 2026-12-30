//! NVENC, NVIDIA's encoder.
use super::nv_api::*;
use super::{Card, Effort, Ptr, Took, Want};
use crate::codec::Codec;
use std::collections::VecDeque;
use std::ffi::{CStr, c_void};
use std::mem::zeroed;

/// The driver has to be at least this new: 12.1, from spring 2023.
const VERSION: u32 = 12 | 1 << 24;
/// How `NvEncodeAPIGetMaxSupportedVersion` writes the same thing.
pub const NEEDS: u32 = 12 << 4 | 1;
// Two flags for a picture, which the made bindings leave out.
const FORCE_IDR: u32 = 2;
const END: u32 = 8;
pub type Create = unsafe extern "C" fn(*mut NV_ENCODE_API_FUNCTION_LIST) -> NVENCSTATUS;

const fn ver(n: u32) -> u32 {
    VERSION | n << 16 | 7 << 28
}
const TOP: u32 = 1 << 31;

struct Slot {
    registered: Ptr,
    out: Ptr,
    /// While the encoder reads the texture.
    mapped: Ptr,
}

pub struct Nvidia {
    api: Box<NV_ENCODE_API_FUNCTION_LIST>,
    enc: Ptr,
    config: Box<NV_ENC_CONFIG>,
    init: Box<NV_ENC_INITIALIZE_PARAMS>,
    slots: Vec<Slot>,
    /// Handed in, but the encoder wants to see more before it makes them.
    held: VecDeque<usize>,
    /// Being made, in the order they come out.
    ready: VecDeque<usize>,
    kbps: u32,
    n: u32,
    pub bframes: u32,
    over: bool,
}
// The driver takes calls from any thread, one at a time.
unsafe impl Send for Nvidia {}

macro_rules! call {
    ($s:expr, $f:ident, $($a:expr),*) => {{
        let r = match $s.api.$f {
            Some(f) => f($s.enc.0, $($a),*),
            None => NV_ENC_ERR_UNIMPLEMENTED,
        };
        $s.check(r, stringify!($f))
    }};
}

fn same(a: &GUID, b: &GUID) -> bool {
    (a.Data1, a.Data2, a.Data3, a.Data4) == (b.Data1, b.Data2, b.Data3, b.Data4)
}

impl Nvidia {
    fn check(&self, r: NVENCSTATUS, what: &str) -> Result<(), String> {
        if r == NV_ENC_SUCCESS {
            return Ok(());
        }
        let more = self.api.nvEncGetLastErrorString.filter(|_| !self.enc.0.is_null()).map(|f| unsafe {
            let p = f(self.enc.0);
            if p.is_null() { String::new() } else { CStr::from_ptr(p).to_string_lossy().trim().to_string() }
        });
        Err(format!("{what} gave {r}{}", more.filter(|m| !m.is_empty()).map(|m| format!(" ({m})")).unwrap_or_default()))
    }
    fn can(&self, codec: GUID, what: NV_ENC_CAPS) -> i32 {
        unsafe {
            let mut p = NV_ENC_CAPS_PARAM { version: ver(1), capsToQuery: what, ..zeroed() };
            let mut v = 0;
            call!(self, nvEncGetEncodeCaps, codec, &mut p, &mut v).map_or(0, |_| v)
        }
    }

    /// `device` is the Direct3D device, and `textures` are NV12 pictures of the right size made on it.
    ///
    /// # Safety
    /// `create` must be the driver's `NvEncodeAPICreateInstance`, and the pointers must outlive this.
    pub unsafe fn open(create: Create, device: *mut c_void, textures: &[*mut c_void], w: Want) -> Result<Nvidia, String> {
        unsafe {
            let mut api: Box<NV_ENCODE_API_FUNCTION_LIST> = Box::new(zeroed());
            api.version = ver(2);
            let r = create(&mut *api);
            let mut s = Nvidia { api, enc: Ptr(std::ptr::null_mut()), config: Box::new(zeroed()), init: Box::new(zeroed()), slots: vec![], held: Default::default(), ready: Default::default(), kbps: w.kbps, n: 0, bframes: 0, over: false };
            s.check(r, "NvEncodeAPICreateInstance")?;
            let mut p = NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS { version: ver(1), deviceType: NV_ENC_DEVICE_TYPE_DIRECTX, device, apiVersion: VERSION, ..zeroed() };
            let mut enc = std::ptr::null_mut();
            let r = s.api.nvEncOpenEncodeSessionEx.map_or(NV_ENC_ERR_UNIMPLEMENTED, |f| f(&mut p, &mut enc));
            s.enc = Ptr(enc); // even after an error it may need closing
            s.check(r, "nvEncOpenEncodeSessionEx")?;

            let codec = match w.codec {
                Codec::H264 => NV_ENC_CODEC_H264_GUID,
                Codec::Hevc => NV_ENC_CODEC_HEVC_GUID,
                Codec::Av1 => NV_ENC_CODEC_AV1_GUID,
            };
            let (mut n, mut got) = (0, 0);
            call!(s, nvEncGetEncodeGUIDCount, &mut n)?;
            let mut all = vec![codec; n as usize];
            call!(s, nvEncGetEncodeGUIDs, all.as_mut_ptr(), n, &mut got)?;
            if !all.iter().take(got as usize).any(|g| same(g, &codec)) {
                return Err(format!("it can't make {}", w.codec.name()));
            }
            if (s.can(codec, NV_ENC_CAPS_WIDTH_MAX) as u32) < w.w || (s.can(codec, NV_ENC_CAPS_HEIGHT_MAX) as u32) < w.h {
                return Err(format!("{}x{} is too big for it", w.w, w.h));
            }
            s.bframes = w.bframes.min(s.can(codec, NV_ENC_CAPS_NUM_MAX_BFRAMES).max(0) as u32);

            // One encoder has to keep up with a game running, so big pictures get a quicker level.
            const LEVELS: [GUID; 7] = [NV_ENC_PRESET_P1_GUID, NV_ENC_PRESET_P2_GUID, NV_ENC_PRESET_P3_GUID, NV_ENC_PRESET_P4_GUID, NV_ENC_PRESET_P5_GUID, NV_ENC_PRESET_P6_GUID, NV_ENC_PRESET_P7_GUID];
            let level = level(&w);
            let mut pre: Box<NV_ENC_PRESET_CONFIG> = Box::new(zeroed());
            (pre.version, pre.presetCfg.version) = (ver(4) | TOP, ver(8) | TOP);
            call!(s, nvEncGetEncodePresetConfigEx, codec, LEVELS[level - 1], NV_ENC_TUNING_INFO_HIGH_QUALITY, &mut *pre)?;
            *s.config = pre.presetCfg;
            s.fill(&w, codec);

            *s.init = NV_ENC_INITIALIZE_PARAMS {
                version: ver(6) | TOP,
                encodeGUID: codec,
                presetGUID: LEVELS[level - 1],
                encodeWidth: w.w,
                encodeHeight: w.h,
                darWidth: w.w,
                darHeight: w.h,
                frameRateNum: w.fps,
                frameRateDen: 1,
                enablePTD: 1,
                encodeConfig: &mut *s.config,
                maxEncodeWidth: w.w,
                maxEncodeHeight: w.h,
                tuningInfo: NV_ENC_TUNING_INFO_HIGH_QUALITY,
                ..zeroed()
            };
            let init: *mut _ = &mut *s.init;
            call!(s, nvEncInitializeEncoder, init)?;

            for t in textures {
                let mut r = NV_ENC_REGISTER_RESOURCE { version: ver(4), resourceType: NV_ENC_INPUT_RESOURCE_TYPE_DIRECTX, width: w.w, height: w.h, resourceToRegister: *t, bufferFormat: NV_ENC_BUFFER_FORMAT_NV12, bufferUsage: NV_ENC_INPUT_IMAGE, ..zeroed() };
                call!(s, nvEncRegisterResource, &mut r)?;
                // Listed right away, so closing gives it back even if the next call fails.
                s.slots.push(Slot { registered: Ptr(r.registeredResource), out: Ptr(std::ptr::null_mut()), mapped: Ptr(std::ptr::null_mut()) });
                let mut b = NV_ENC_CREATE_BITSTREAM_BUFFER { version: ver(1), ..zeroed() };
                call!(s, nvEncCreateBitstreamBuffer, &mut b)?;
                s.slots.last_mut().unwrap().out = Ptr(b.bitstreamBuffer);
            }
            Ok(s)
        }
    }

    fn fill(&mut self, w: &Want, codec: GUID) {
        let gop = w.fps * w.key_secs;
        let (temporal, vbv) = (self.can(codec, NV_ENC_CAPS_SUPPORT_TEMPORAL_AQ) > 0, self.can(codec, NV_ENC_CAPS_SUPPORT_CUSTOM_VBV_BUF_SIZE) > 0);
        let b = self.bframes;
        let c = &mut *self.config;
        c.version = ver(8) | TOP;
        (c.gopLength, c.frameIntervalP) = (gop, b as i32 + 1);
        let r = &mut c.rcParams;
        r.rateControlMode = NV_ENC_PARAMS_RC_CBR;
        (r.averageBitRate, r.maxBitRate) = (w.kbps * 1000, w.kbps * 1000);
        if vbv {
            (r.vbvBufferSize, r.vbvInitialDelay) = (w.kbps * 1000, w.kbps * 1000); // one second, so bitrate stays even
        }
        // Looking further ahead costs the game some of its graphics card, and viewers a delay.
        r.set_enableLookahead(0);
        r.lookaheadDepth = 0;
        r.set_enableAQ((w.effort != Effort::Light) as u32);
        r.set_aqStrength(0);
        r.set_enableTemporalAQ((w.effort == Effort::Best && temporal) as u32);
        r.multiPass = if w.effort == Effort::Light { NV_ENC_MULTI_PASS_DISABLED } else { NV_ENC_TWO_PASS_QUARTER_RESOLUTION };
        let refs = |m: NV_ENC_BFRAME_REF_MODE| if b < 2 { NV_ENC_BFRAME_REF_MODE_DISABLED } else { m };
        // Every keyframe can start a stream, and players are told which colors these are.
        unsafe {
            match w.codec {
                Codec::H264 => {
                    c.profileGUID = NV_ENC_H264_PROFILE_HIGH_GUID;
                    let h = &mut c.encodeCodecConfig.h264Config;
                    (h.idrPeriod, h.chromaFormatIDC, h.level) = (gop, 1, 0);
                    h.set_repeatSPSPPS(1);
                    h.set_outputAUD(0);
                    h.useBFramesAsRef = refs(h.useBFramesAsRef);
                    colors(&mut h.h264VUIParameters);
                }
                Codec::Hevc => {
                    c.profileGUID = NV_ENC_HEVC_PROFILE_MAIN_GUID;
                    let h = &mut c.encodeCodecConfig.hevcConfig;
                    (h.idrPeriod, h.level, h.tier) = (gop, 0, 0);
                    h.set_chromaFormatIDC(1);
                    h.set_repeatSPSPPS(1);
                    h.set_outputAUD(0);
                    h.useBFramesAsRef = refs(h.useBFramesAsRef);
                    colors(&mut h.hevcVUIParameters);
                }
                Codec::Av1 => {
                    c.profileGUID = NV_ENC_AV1_PROFILE_MAIN_GUID;
                    let a = &mut c.encodeCodecConfig.av1Config;
                    a.idrPeriod = gop;
                    a.set_chromaFormatIDC(1);
                    a.set_repeatSeqHdr(1);
                    a.set_outputAnnexBFormat(0);
                    a.useBFramesAsRef = refs(a.useBFramesAsRef);
                    (a.colorPrimaries, a.transferCharacteristics, a.matrixCoefficients, a.colorRange) = (NV_ENC_VUI_COLOR_PRIMARIES_BT709, NV_ENC_VUI_TRANSFER_CHARACTERISTIC_BT709, NV_ENC_VUI_MATRIX_COEFFS_BT709, 0);
                }
            }
        }
    }

    /// The texture belongs to the app again.
    fn unmap(&mut self, i: usize) {
        let m = std::mem::replace(&mut self.slots[i].mapped, Ptr(std::ptr::null_mut()));
        if !m.0.is_null() {
            let _ = unsafe { call!(self, nvEncUnmapInputResource, m.0) };
        }
    }
    fn set_rate(&mut self, kbps: u32) {
        let was = (self.config.rcParams.averageBitRate, self.config.rcParams.vbvBufferSize);
        let r = &mut self.config.rcParams;
        (r.averageBitRate, r.maxBitRate) = (kbps * 1000, kbps * 1000);
        if was.1 > 0 {
            (r.vbvBufferSize, r.vbvInitialDelay) = (kbps * 1000, kbps * 1000);
        }
        self.kbps = kbps; // a refusal isn't asked again for every picture
        unsafe {
            let mut p: Box<NV_ENC_RECONFIGURE_PARAMS> = Box::new(zeroed());
            p.version = ver(1) | TOP;
            p.reInitEncodeParams = *self.init;
            let _ = call!(self, nvEncReconfigureEncoder, &mut *p);
        }
    }
}

/// NVIDIA's quality levels run from 1, quickest, to 7.
fn level(w: &Want) -> usize {
    let usual = match w.effort {
        Effort::Light => 3,
        Effort::Balanced => 5,
        Effort::Best => 6,
    };
    let load = w.w as u64 * w.h as u64 * w.fps as u64;
    if load > 2560 * 1440 * 60 { usual - 2 } else { usual }
}

fn colors(v: &mut NV_ENC_CONFIG_H264_VUI_PARAMETERS) {
    (v.videoSignalTypePresentFlag, v.videoFormat, v.videoFullRangeFlag) = (1, NV_ENC_VUI_VIDEO_FORMAT_UNSPECIFIED, 0);
    (v.colourDescriptionPresentFlag, v.colourPrimaries, v.transferCharacteristics, v.colourMatrix) = (1, NV_ENC_VUI_COLOR_PRIMARIES_BT709, NV_ENC_VUI_TRANSFER_CHARACTERISTIC_BT709, NV_ENC_VUI_MATRIX_COEFFS_BT709);
}

impl Card for Nvidia {
    fn bframes(&self) -> u32 {
        self.bframes
    }
    fn send(&mut self, i: usize, us: u64, key: bool, kbps: u32) -> Result<(), String> {
        if kbps != self.kbps {
            self.set_rate(kbps);
        }
        unsafe {
            let mut m = NV_ENC_MAP_INPUT_RESOURCE { version: ver(4), registeredResource: self.slots[i].registered.0, ..zeroed() };
            call!(self, nvEncMapInputResource, &mut m)?;
            self.slots[i].mapped = Ptr(m.mappedResource);
            let mut p: Box<NV_ENC_PIC_PARAMS> = Box::new(zeroed());
            p.version = ver(6) | TOP;
            (p.inputWidth, p.inputHeight, p.inputPitch) = (self.init.encodeWidth, self.init.encodeHeight, self.init.encodeWidth);
            (p.inputBuffer, p.bufferFmt, p.outputBitstream) = (m.mappedResource, m.mappedBufferFmt, self.slots[i].out.0);
            (p.pictureStruct, p.inputTimeStamp, p.frameIdx) = (NV_ENC_PIC_STRUCT_FRAME, us, self.n);
            p.encodePicFlags = if key { FORCE_IDR } else { 0 };
            self.n = self.n.wrapping_add(1);
            let r = self.api.nvEncEncodePicture.map_or(NV_ENC_ERR_UNIMPLEMENTED, |f| f(self.enc.0, &mut *p));
            self.held.push_back(i);
            match r {
                NV_ENC_ERR_NEED_MORE_INPUT => Ok(()), // a B-frame, made after the picture it leans on
                r => {
                    self.check(r, "nvEncEncodePicture")?;
                    self.ready.append(&mut self.held);
                    Ok(())
                }
            }
        }
    }
    fn take(&mut self, rush: bool) -> Result<Took, String> {
        // Asking waits until the picture is done. Leaving one behind means it nearly always is.
        if self.ready.len() <= !rush as usize {
            return Ok(if self.over || self.held.is_empty() && self.ready.is_empty() { Took::Over } else { Took::Later });
        }
        let i = self.ready.pop_front().unwrap();
        unsafe {
            let mut l: Box<NV_ENC_LOCK_BITSTREAM> = Box::new(zeroed());
            (l.version, l.outputBitstream) = (ver(1) | TOP, self.slots[i].out.0);
            if let Err(e) = call!(self, nvEncLockBitstream, &mut *l) {
                self.unmap(i);
                return Err(e);
            }
            let d = if l.bitstreamBufferPtr.is_null() { vec![] } else { std::slice::from_raw_parts(l.bitstreamBufferPtr as *const u8, l.bitstreamSizeInBytes as usize).to_vec() };
            let us = l.outputTimeStamp;
            let r = call!(self, nvEncUnlockBitstream, self.slots[i].out.0);
            self.unmap(i);
            r?;
            Ok(Took::Frame(us, i, d))
        }
    }
    fn finish(&mut self) -> Result<(), String> {
        if std::mem::replace(&mut self.over, true) || self.n == 0 {
            return Ok(());
        }
        unsafe {
            let mut p: Box<NV_ENC_PIC_PARAMS> = Box::new(zeroed());
            (p.version, p.encodePicFlags) = (ver(6) | TOP, END);
            call!(self, nvEncEncodePicture, &mut *p)?;
        }
        self.ready.append(&mut self.held);
        Ok(())
    }
}

impl Drop for Nvidia {
    fn drop(&mut self) {
        if self.enc.0.is_null() {
            return;
        }
        let _ = self.finish(); // it must not be closed with pictures still inside
        (0..self.slots.len()).for_each(|i| self.unmap(i));
        for s in &self.slots {
            unsafe {
                if !s.out.0.is_null() {
                    let _ = call!(self, nvEncDestroyBitstreamBuffer, s.out.0);
                }
                let _ = call!(self, nvEncUnregisterResource, s.registered.0);
            }
        }
        if let Some(f) = self.api.nvEncDestroyEncoder {
            unsafe { f(self.enc.0) };
        }
    }
}
