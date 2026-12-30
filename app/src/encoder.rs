//! H.264, HEVC and AV1 encoding. NVIDIA's and AMD's encoders are spoken to directly (`orbyte_core::card`), which
//! gives a better picture. Everything else goes through Windows Media Foundation: Intel's encoder, any card where
//! the direct way doesn't work, and Microsoft's processor encoder when asked or when there is none.
use crate::gpu::{Gpu, Target};
use orbyte_core::card::{self, Card, Effort, SLOTS};
use orbyte_core::codec::{Codec, Frame, Parser};
use orbyte_core::h264::Order;
use std::cell::RefCell;
use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, TrySendError, sync_channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::E_NOTIMPL;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree};
use windows::Win32::System::Variant::{VARIANT, VT_BOOL, VT_UI4};
use windows::core::{GUID, Interface, PCSTR, PCWSTR, Result, s, w};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    pub w: u32,
    pub h: u32,
    pub fps: u32,
    pub kbps: u32,
    pub hardware: bool,
    /// Speak to NVIDIA's and AMD's encoders directly instead of through Windows.
    pub direct: bool,
    pub codec: Codec,
    /// Seconds between keyframes, and B-frames in a row (0 or 2).
    pub key_secs: u32,
    pub bframes: u32,
    /// Quality against speed, 0 to 100. None leaves the encoder's own balance.
    pub effort: Option<u32>,
}

/// Finished frame: time in microseconds, and the picture.
pub type Out = Box<dyn FnMut(u64, Frame) + Send>;

struct Send2(IMFSample);
unsafe impl Send for Send2 {} // Media Foundation samples are free-threaded

enum Way {
    Windows(SyncSender<Send2>),
    /// Texture numbers and times, the textures themselves, and the numbers nobody is using.
    Direct(SyncSender<(usize, u64)>, Vec<ID3D11Texture2D>, Arc<Mutex<Vec<usize>>>),
}

pub struct Encoder {
    pub set: Settings,
    pub name: String,
    pub direct: bool,
    way: Option<Way>,
    thread: Option<std::thread::JoinHandle<()>>,
    conv: Converter,
    want_key: Arc<AtomicBool>,
    /// Bitrate to use from now on, in kbps.
    rate: Arc<AtomicU32>,
    order: Arc<Mutex<Order>>,
    /// Frames skipped because the encoder couldn't keep up.
    pub skipped: Arc<AtomicU32>,
    failed: Arc<AtomicBool>,
}

fn pair(a: u32, b: u32) -> u64 {
    (a as u64) << 32 | b as u64
}

fn video_type(sub: &GUID, s: &Settings) -> Result<IMFMediaType> {
    unsafe {
        let t = MFCreateMediaType()?;
        t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        t.SetGUID(&MF_MT_SUBTYPE, sub)?;
        t.SetUINT64(&MF_MT_FRAME_SIZE, pair(s.w, s.h))?;
        t.SetUINT64(&MF_MT_FRAME_RATE, pair(s.fps, 1))?;
        t.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pair(1, 1))?;
        t.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
        t.SetUINT32(&MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0 as u32)?;
        t.SetUINT32(&MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709.0 as u32)?;
        t.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32)?;
        t.SetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0 as u32)?;
        Ok(t)
    }
}

fn nv12(g: &Gpu, s: &Settings, usage: D3D11_USAGE, bind: u32, access: u32) -> Result<ID3D11Texture2D> {
    let d = D3D11_TEXTURE2D_DESC { Width: s.w, Height: s.h, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_NV12, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: usage, BindFlags: bind, CPUAccessFlags: access, MiscFlags: 0 };
    let mut t = None;
    unsafe { g.dev.CreateTexture2D(&d, None, Some(&mut t)) }.map(|_| t.unwrap())
}

/// Turns the finished picture (BGRA) into what encoders take (NV12), on the graphics card.
struct Converter {
    vctx: ID3D11VideoContext,
    vdev: ID3D11VideoDevice,
    en: ID3D11VideoProcessorEnumerator,
    vp: ID3D11VideoProcessor,
    /// Not needed for direct encoding, which has textures of its own.
    pool: Option<IMFVideoSampleAllocatorEx>,
    /// Processor encoding only: plain memory copies.
    cpu: Option<(ID3D11Texture2D, ID3D11Texture2D)>,
    s: Settings,
    /// Made once for each picture and used again. There are only a few, and they take turns.
    ins: RefCell<Vec<(ID3D11Texture2D, ID3D11VideoProcessorInputView)>>,
    outs: RefCell<Vec<(ID3D11Texture2D, u32, ID3D11VideoProcessorOutputView)>>,
}

impl Converter {
    fn new(g: &Gpu, mgr: Option<&IMFDXGIDeviceManager>, s: Settings, cpu: bool) -> Result<Converter> {
        unsafe {
            let vdev: ID3D11VideoDevice = g.dev.cast()?;
            let vctx: ID3D11VideoContext = g.ctx.cast()?;
            let r = DXGI_RATIONAL { Numerator: s.fps, Denominator: 1 };
            let desc = D3D11_VIDEO_PROCESSOR_CONTENT_DESC {
                InputFrameFormat: D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
                InputFrameRate: r,
                InputWidth: s.w,
                InputHeight: s.h,
                OutputFrameRate: r,
                OutputWidth: s.w,
                OutputHeight: s.h,
                Usage: D3D11_VIDEO_USAGE_OPTIMAL_SPEED,
            };
            let en = vdev.CreateVideoProcessorEnumerator(&desc)?;
            let vp = vdev.CreateVideoProcessor(&en, 0)?;
            vctx.VideoProcessorSetStreamAutoProcessingMode(&vp, 0, false);
            // full-range RGB in; BT.709 studio-range YUV out
            vctx.VideoProcessorSetStreamColorSpace(&vp, 0, &D3D11_VIDEO_PROCESSOR_COLOR_SPACE { _bitfield: 0 });
            vctx.VideoProcessorSetOutputColorSpace(&vp, &D3D11_VIDEO_PROCESSOR_COLOR_SPACE { _bitfield: 1 << 2 | 1 << 4 });
            let pool = match mgr {
                Some(mgr) => {
                    let mut p: *mut std::ffi::c_void = std::ptr::null_mut();
                    MFCreateVideoSampleAllocatorEx(&IMFVideoSampleAllocatorEx::IID, &mut p)?;
                    let pool = IMFVideoSampleAllocatorEx::from_raw(p);
                    pool.SetDirectXManager(mgr)?;
                    let mut a = None;
                    MFCreateAttributes(&mut a, 2)?;
                    let a = a.unwrap();
                    a.SetUINT32(&MF_SA_D3D11_BINDFLAGS, D3D11_BIND_RENDER_TARGET.0 as u32)?;
                    a.SetUINT32(&MF_SA_D3D11_USAGE, D3D11_USAGE_DEFAULT.0 as u32)?;
                    pool.InitializeSampleAllocatorEx(3, 12, &a, &video_type(&MFVideoFormat_NV12, &s)?)?;
                    Some(pool)
                }
                None => None,
            };
            let cpu = if cpu {
                let mk = |usage, bind, access| nv12(g, &s, usage, bind, access);
                Some((mk(D3D11_USAGE_DEFAULT, D3D11_BIND_RENDER_TARGET.0 as u32, 0)?, mk(D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32)?))
            } else {
                None
            };
            Ok(Converter { vctx, vdev, en, vp, pool, cpu, s, ins: Default::default(), outs: Default::default() })
        }
    }

    fn view_in(&self, from: &ID3D11Texture2D) -> Result<ID3D11VideoProcessorInputView> {
        let mut l = self.ins.borrow_mut();
        if let Some(v) = l.iter().find(|v| v.0 == *from) {
            return Ok(v.1.clone());
        }
        let d = D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC { FourCC: 0, ViewDimension: D3D11_VPIV_DIMENSION_TEXTURE2D, Anonymous: Default::default() };
        let mut v = None;
        unsafe { self.vdev.CreateVideoProcessorInputView(from, &self.en, &d, Some(&mut v))? };
        if l.len() >= 4 {
            l.clear(); // the scene's own picture and the one for scene changes, which comes and goes
        }
        l.push((from.clone(), v.clone().unwrap()));
        Ok(v.unwrap())
    }
    fn view_out(&self, to: &ID3D11Texture2D, slice: u32) -> Result<ID3D11VideoProcessorOutputView> {
        let mut l = self.outs.borrow_mut();
        if let Some(v) = l.iter().find(|v| v.0 == *to && v.1 == slice) {
            return Ok(v.2.clone());
        }
        let mut d = D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC { ViewDimension: D3D11_VPOV_DIMENSION_TEXTURE2D, ..Default::default() };
        let mut t = D3D11_TEXTURE2D_DESC::default();
        let mut v = None;
        unsafe {
            to.GetDesc(&mut t);
            if t.ArraySize > 1 {
                d.ViewDimension = D3D11_VPOV_DIMENSION_TEXTURE2DARRAY;
                d.Anonymous.Texture2DArray = D3D11_TEX2D_ARRAY_VPOV { MipSlice: 0, FirstArraySlice: slice, ArraySize: 1 };
            }
            self.vdev.CreateVideoProcessorOutputView(to, &self.en, &d, Some(&mut v))?;
        }
        if l.len() >= 16 {
            l.clear();
        }
        l.push((to.clone(), slice, v.clone().unwrap()));
        Ok(v.unwrap())
    }
    fn blit(&self, from: &Target, to: &ID3D11Texture2D, slice: u32) -> Result<()> {
        let (iv, ov) = (self.view_in(&from.tex)?, self.view_out(to, slice)?);
        let mut st = [D3D11_VIDEO_PROCESSOR_STREAM { Enable: true.into(), pInputSurface: ManuallyDrop::new(Some(iv)), ..Default::default() }];
        unsafe {
            let r = self.vctx.VideoProcessorBlt(&self.vp, &ov, 0, &st);
            ManuallyDrop::drop(&mut st[0].pInputSurface);
            r
        }
    }

    /// None when every buffer is still in use, meaning the encoder is behind.
    fn sample(&self, g: &Gpu, from: &Target) -> Result<Option<IMFSample>> {
        unsafe {
            if let Some((mid, read)) = &self.cpu {
                self.blit(from, mid, 0)?;
                g.ctx.CopyResource(read, mid);
                let mut m = D3D11_MAPPED_SUBRESOURCE::default();
                g.ctx.Map(read, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
                let (w, rows) = (self.s.w as usize, self.s.h as usize * 3 / 2);
                let buf = MFCreateMemoryBuffer((w * rows) as u32);
                let r = buf.and_then(|b| {
                    let mut p = std::ptr::null_mut();
                    b.Lock(&mut p, None, None)?;
                    for y in 0..rows {
                        std::ptr::copy_nonoverlapping((m.pData as *const u8).add(y * m.RowPitch as usize), p.add(y * w), w);
                    }
                    b.Unlock()?;
                    b.SetCurrentLength((w * rows) as u32)?;
                    let s = MFCreateSample()?;
                    s.AddBuffer(&b)?;
                    Ok(Some(s))
                });
                g.ctx.Unmap(read, 0);
                return r;
            }
            let s = match self.pool.as_ref().ok_or(E_NOTIMPL)?.AllocateSample() {
                Ok(s) => s,
                Err(e) if e.code() == MF_E_SAMPLEALLOCATOR_EMPTY => return Ok(None),
                Err(e) => return Err(e),
            };
            let b: IMFDXGIBuffer = s.GetBufferByIndex(0)?.cast()?;
            let mut p: *mut std::ffi::c_void = std::ptr::null_mut();
            b.GetResource(&ID3D11Texture2D::IID, &mut p)?;
            self.blit(from, &ID3D11Texture2D::from_raw(p), b.GetSubresourceIndex()?)?;
            let b = s.GetBufferByIndex(0)?;
            b.SetCurrentLength(b.GetMaxLength()?)?;
            Ok(Some(s))
        }
    }
}

fn subtype(c: Codec) -> &'static GUID {
    match c {
        Codec::H264 => &MFVideoFormat_H264,
        Codec::Hevc => &MFVideoFormat_HEVC,
        Codec::Av1 => &MFVideoFormat_AV1,
    }
}
/// The formats this PC's graphics card can make.
pub fn can_make() -> Vec<&'static str> {
    [Codec::H264, Codec::Hevc, Codec::Av1].into_iter().filter(|c| !hardware(*c).is_empty()).map(Codec::name).collect()
}

/// Every hardware encoder for a format, best first.
fn hardware(codec: Codec) -> Vec<(String, IMFActivate)> {
    unsafe {
        let out = MFT_REGISTER_TYPE_INFO { guidMajorType: MFMediaType_Video, guidSubtype: *subtype(codec) };
        let (mut list, mut n) = (std::ptr::null_mut(), 0);
        if MFTEnumEx(MFT_CATEGORY_VIDEO_ENCODER, MFT_ENUM_FLAG_HARDWARE | MFT_ENUM_FLAG_SORTANDFILTER, None, Some(&out), &mut list, &mut n).is_err() || list.is_null() {
            return vec![];
        }
        let v = (0..n as usize)
            .filter_map(|i| std::ptr::read(list.add(i)))
            .map(|a| {
                let mut buf = [0u16; 128];
                let mut len = 0;
                let _ = a.GetString(&MFT_FRIENDLY_NAME_Attribute, &mut buf, Some(&mut len));
                (String::from_utf16_lossy(&buf[..(len as usize).min(127)]), a)
            })
            .collect();
        CoTaskMemFree(Some(list as _));
        v
    }
}

fn var_u32(v: u32) -> VARIANT {
    let mut x = VARIANT::default();
    unsafe {
        let i = &mut *x.Anonymous.Anonymous;
        i.vt = VT_UI4;
        i.Anonymous.ulVal = v;
    }
    x
}
fn var_bool(v: bool) -> VARIANT {
    let mut x = VARIANT::default();
    unsafe {
        let i = &mut *x.Anonymous.Anonymous;
        i.vt = VT_BOOL;
        i.Anonymous.boolVal = v.into();
    }
    x
}

struct Mft {
    t: IMFTransform,
    events: Option<IMFMediaEventGenerator>,
    codec: Option<ICodecAPI>,
}
unsafe impl Send for Mft {}

fn setup(t: IMFTransform, mgr: &IMFDXGIDeviceManager, s: &Settings, hw: bool) -> Result<Mft> {
    unsafe {
        if let Ok(a) = t.GetAttributes() {
            let _ = a.SetUINT32(&MF_TRANSFORM_ASYNC_UNLOCK, 1);
            let _ = a.SetUINT32(&MF_LOW_LATENCY, (s.bframes == 0) as u32);
        }
        if hw {
            t.ProcessMessage(MFT_MESSAGE_SET_D3D_MANAGER, mgr.as_raw() as usize)?;
        }
        let codec: Option<ICodecAPI> = t.cast().ok();
        if let Some(c) = &codec {
            // Not every encoder supports every option, so refusals are fine.
            let _ = c.SetValue(&CODECAPI_AVEncCommonRateControlMode, &var_u32(eAVEncCommonRateControlMode_CBR.0 as u32));
            let _ = c.SetValue(&CODECAPI_AVEncCommonMeanBitRate, &var_u32(s.kbps * 1000));
            let _ = c.SetValue(&CODECAPI_AVEncMPVGOPSize, &var_u32(s.fps * s.key_secs));
            let _ = c.SetValue(&CODECAPI_AVEncCommonBufferSize, &var_u32(s.kbps * 1000)); // one second, so bitrate stays even
            let _ = c.SetValue(&CODECAPI_AVEncMPVDefaultBPictureCount, &var_u32(s.bframes));
            let _ = c.SetValue(&CODECAPI_AVLowLatencyMode, &var_bool(s.bframes == 0));
            if let Some(q) = s.effort {
                let _ = c.SetValue(&CODECAPI_AVEncCommonQualityVsSpeed, &var_u32(q));
            }
        }
        let out = video_type(subtype(s.codec), s)?;
        out.SetUINT32(&MF_MT_AVG_BITRATE, s.kbps * 1000)?;
        // Best profile first; the last try leaves the choice to the encoder.
        let tries: &[Option<i32>] = match s.codec {
            Codec::H264 => &[Some(eAVEncH264VProfile_High.0), Some(eAVEncH264VProfile_Main.0)],
            Codec::Hevc => &[Some(eAVEncH265VProfile_Main_420_8.0), None],
            Codec::Av1 => &[None],
        };
        let mut r = Ok(());
        for p in tries {
            match p {
                Some(p) => out.SetUINT32(&MF_MT_MPEG2_PROFILE, *p as u32)?,
                None => drop(out.DeleteItem(&MF_MT_MPEG2_PROFILE)),
            }
            r = t.SetOutputType(0, &out, 0);
            if r.is_ok() {
                break;
            }
        }
        r?;
        t.SetInputType(0, &video_type(&MFVideoFormat_NV12, s)?, 0)?;
        t.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)?;
        t.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)?;
        let events = if hw { Some(t.cast()?) } else { None };
        Ok(Mft { t, events, codec })
    }
}

impl Mft {
    /// Take one finished frame, if there is one.
    fn take(&self) -> Result<Option<(u64, Vec<u8>)>> {
        unsafe {
            let info = self.t.GetOutputStreamInfo(0)?;
            let own = info.dwFlags & (MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 | MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES.0) as u32 != 0;
            let mut o = [MFT_OUTPUT_DATA_BUFFER::default()];
            if !own {
                let s = MFCreateSample()?;
                s.AddBuffer(&MFCreateMemoryBuffer(info.cbSize.max(1 << 20))?)?;
                o[0].pSample = ManuallyDrop::new(Some(s));
            }
            let mut st = 0;
            let r = self.t.ProcessOutput(0, &mut o, &mut st);
            let sample = ManuallyDrop::take(&mut o[0].pSample);
            ManuallyDrop::drop(&mut o[0].pEvents);
            match r {
                Ok(()) => {}
                Err(e) if e.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => return Ok(None),
                Err(e) if e.code() == MF_E_TRANSFORM_STREAM_CHANGE => {
                    self.t.SetOutputType(0, &self.t.GetOutputAvailableType(0, 0)?, 0)?;
                    return Ok(None);
                }
                Err(e) => return Err(e),
            }
            let Some(s) = sample else { return Ok(None) };
            let ts = s.GetSampleTime()?.max(0) as u64 / 10;
            let b = s.ConvertToContiguousBuffer()?;
            let (mut p, mut n) = (std::ptr::null_mut(), 0);
            b.Lock(&mut p, None, Some(&mut n))?;
            let d = std::slice::from_raw_parts(p, n as usize).to_vec();
            b.Unlock()?;
            Ok(Some((ts, d)))
        }
    }

    /// Parameter sets that some encoders give up front instead of in the stream.
    fn header(&self) -> Vec<u8> {
        unsafe {
            let mut buf = [0u8; 512];
            let mut n = 0;
            match self.t.GetOutputCurrentType(0).and_then(|t| t.GetBlob(&MF_MT_MPEG_SEQUENCE_HEADER, &mut buf, Some(&mut n))) {
                Ok(()) => buf[..n as usize].to_vec(),
                Err(_) => vec![],
            }
        }
    }

    fn run(self, codec: Codec, rx: Receiver<Send2>, key: Arc<AtomicBool>, rate: Arc<AtomicU32>, order: Arc<Mutex<Order>>, mut out: Out) -> Result<()> {
        let mut at = rate.load(Relaxed);
        let mut parser = Parser::new(codec);
        let mut give = |m: &Mft, ts: u64, d: Vec<u8>| {
            let mut f = parser.frame(&d);
            if f.key && f.config.is_none() {
                parser.frame(&m.header());
                f = parser.frame(&d);
            }
            if !f.data.is_empty() {
                let (dts, cts) = order.lock().unwrap().take(ts, f.key);
                f.cts = cts;
                out(dts, f);
            }
        };
        let mut pending: Option<Send2> = None;
        let mut credits = if self.events.is_some() { 0 } else { u32::MAX };
        let mut closing: Option<Instant> = None;
        loop {
            if let Some(ev) = &self.events {
                loop {
                    let e = match unsafe { ev.GetEvent(MF_EVENT_FLAG_NO_WAIT) } {
                        Ok(e) => e,
                        Err(e) if e.code() == MF_E_NO_EVENTS_AVAILABLE => break,
                        Err(e) => return Err(e),
                    };
                    let kind = MF_EVENT_TYPE(unsafe { e.GetType()? } as i32);
                    if kind == METransformNeedInput {
                        credits += 1;
                    } else if kind == METransformHaveOutput {
                        if let Some((ts, d)) = self.take()? {
                            give(&self, ts, d);
                        }
                    } else if kind == METransformDrainComplete {
                        return Ok(());
                    } else if kind == MEError {
                        unsafe { e.GetStatus()?.ok()? }
                    }
                }
            }
            if closing.is_some_and(|t| t.elapsed() > Duration::from_secs(2)) {
                return Ok(());
            }
            if pending.is_none() && closing.is_none() {
                match rx.recv_timeout(Duration::from_millis(2)) {
                    Ok(s) => pending = Some(s),
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => {
                        closing = Some(Instant::now());
                        unsafe {
                            let _ = self.t.ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0);
                            self.t.ProcessMessage(MFT_MESSAGE_COMMAND_DRAIN, 0)?;
                        }
                        if self.events.is_none() {
                            while let Some((ts, d)) = self.take()? {
                                give(&self, ts, d);
                            }
                            return Ok(());
                        }
                    }
                }
            } else {
                std::thread::sleep(Duration::from_millis(2));
            }
            if credits > 0 {
                if let Some(s) = pending.take() {
                    let want = rate.load(Relaxed);
                    if want != at {
                        at = want;
                        if let Some(c) = &self.codec {
                            let _ = unsafe { c.SetValue(&CODECAPI_AVEncCommonMeanBitRate, &var_u32(want * 1000)) };
                        }
                    }
                    if key.swap(false, Relaxed) {
                        if let Some(c) = &self.codec {
                            let _ = unsafe { c.SetValue(&CODECAPI_AVEncVideoForceKeyFrame, &var_u32(1)) };
                        }
                    }
                    unsafe { self.t.ProcessInput(0, &s.0, 0)? };
                    if self.events.is_some() {
                        credits -= 1;
                    } else {
                        while let Some((ts, d)) = self.take()? {
                            give(&self, ts, d);
                        }
                    }
                }
            }
        }
    }
}

/// Set when the direct way failed, so this run of Orbyte doesn't try it again.
static OFF: AtomicBool = AtomicBool::new(false);
/// It's there from the moment a driver is first spoken to until its first pictures are out. Still there at the next
/// start means the driver took Orbyte down with it, and then the direct way stays off until you turn it on again.
fn note() -> std::path::PathBuf {
    crate::app::folder().join("direct-encoding.txt")
}
/// Did the direct way crash Orbyte? Ask once, at the start.
pub fn crashed() -> bool {
    let bad = std::fs::read_to_string(note()).is_ok_and(|t| t.trim() == env!("CARGO_PKG_VERSION"));
    let _ = std::fs::remove_file(note());
    bad
}
/// Give the direct way another chance.
pub fn forgive() {
    OFF.store(false, Relaxed);
}

/// The graphics card's own encoder, without Windows in between. None when it isn't NVIDIA or AMD.
fn open_card(g: &Gpu, set: &Settings, textures: &[ID3D11Texture2D]) -> std::result::Result<Option<(&'static str, Box<dyn Card>)>, String> {
    let want = card::Want { w: set.w, h: set.h, fps: set.fps, kbps: set.kbps, codec: set.codec, key_secs: set.key_secs, bframes: set.bframes, effort: match set.effort { None => Effort::Balanced, Some(e) if e < 50 => Effort::Light, _ => Effort::Best } };
    let (dev, tex): (_, Vec<_>) = (g.dev.as_raw(), textures.iter().map(|t| t.as_raw()).collect());
    // Drivers live in Windows' own folder, and nowhere else is looked. It stays loaded: closing drivers is asking for trouble.
    let lib = |name: PCWSTR| unsafe { LoadLibraryExW(name, None, LOAD_LIBRARY_SEARCH_SYSTEM32) }.map_err(|e| format!("the driver has no encoder part: {}", e.message()));
    let find = |m, name: PCSTR| unsafe { GetProcAddress(m, name) }.ok_or("the driver is too old");
    unsafe {
        match g.vendor() {
            0x10de => {
                let m = lib(w!("nvEncodeAPI64.dll"))?;
                let newest: unsafe extern "C" fn(*mut u32) -> i32 = std::mem::transmute(find(m, s!("NvEncodeAPIGetMaxSupportedVersion"))?);
                let mut v = 0;
                if newest(&mut v) != 0 || v < card::nvidia::NEEDS {
                    return Err("the NVIDIA driver is too old for it. Version 531.61 or newer works".into());
                }
                let c = card::nvidia::Nvidia::open(std::mem::transmute::<_, card::nvidia::Create>(find(m, s!("NvEncodeAPICreateInstance"))?), dev, &tex, want)?;
                Ok(Some(("NVIDIA NVENC", Box::new(c))))
            }
            0x1002 => {
                let m = lib(w!("amfrt64.dll"))?;
                let ask: unsafe extern "C" fn(*mut u64) -> i32 = std::mem::transmute(find(m, s!("AMFQueryVersion"))?);
                let mut v = 0;
                if ask(&mut v) != 0 {
                    return Err("the AMD driver didn't answer".into());
                }
                let c = card::amd::Amd::open(std::mem::transmute::<_, card::amd::Init>(find(m, s!("AMFInit"))?), v, dev, &tex, want)?;
                Ok(Some(("AMD AMF", Box::new(c))))
            }
            _ => Ok(None),
        }
    }
}

impl Encoder {
    /// None when there's no direct way here. `out` is handed back untouched if it doesn't work.
    fn straight(g: &Gpu, set: Settings, out: Out, log: &orbyte_core::Logger) -> std::result::Result<Encoder, (Out, Option<String>)> {
        if ![0x10de, 0x1002].contains(&g.vendor()) {
            return Err((out, None));
        }
        let made = (|| {
            let conv = Converter::new(g, None, set, false).map_err(|e| e.message())?;
            let textures = (0..SLOTS).map(|_| nv12(g, &set, D3D11_USAGE_DEFAULT, D3D11_BIND_RENDER_TARGET.0 as u32, 0)).collect::<Result<Vec<_>>>().map_err(|e| e.message())?;
            let _ = std::fs::write(note(), env!("CARGO_PKG_VERSION"));
            let r = open_card(g, &set, &textures);
            if !matches!(r, Ok(Some(_))) {
                let _ = std::fs::remove_file(note()); // it said no, which is not a crash
            }
            Ok::<_, String>((conv, textures, r?.ok_or("no encoder")?))
        })();
        let (conv, textures, (name, card)) = match made {
            Ok(m) => m,
            Err(e) => return Err((out, Some(e))),
        };
        let bframes = card.bframes();
        let free = Arc::new(Mutex::new((0..SLOTS).collect::<Vec<_>>()));
        let desk = card::Desk {
            key: Arc::new(AtomicBool::new(true)),
            rate: Arc::new(AtomicU32::new(set.kbps)),
            free: free.clone(),
            order: Arc::new(Mutex::new(Order::new(if bframes > 0 { 2_000_000 / set.fps as u64 } else { 0 }))),
        };
        let (want_key, rate, order, failed) = (desk.key.clone(), desk.rate.clone(), desk.order.clone(), Arc::new(AtomicBool::new(false)));
        let (tx, rx) = sync_channel(SLOTS);
        let (f, log) = (failed.clone(), log.clone());
        let (mut out, mut made) = (out, 0u32);
        let thread = std::thread::Builder::new().name("encoder".into()).spawn(move || {
            let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            let r = card::run(card, set.codec, rx, desk, |dts, frame| {
                made += 1;
                if made == 60 {
                    let _ = std::fs::remove_file(note());
                }
                out(dts, frame);
            });
            let _ = std::fs::remove_file(note());
            if let Err(e) = r {
                log(format!("{name} stopped: {e}"));
                f.store(true, Relaxed);
            }
        });
        match thread {
            Ok(t) => Ok(Encoder { set, name: name.into(), direct: true, way: Some(Way::Direct(tx, textures, free)), thread: Some(t), conv, want_key, rate, order, skipped: Default::default(), failed }),
            Err(e) => Err((Box::new(|_, _| {}), Some(e.to_string()))),
        }
    }

    pub fn new(g: &Gpu, set: Settings, mut out: Out, log: orbyte_core::Logger) -> Result<Encoder> {
        if set.hardware && set.direct && !OFF.load(Relaxed) {
            match Encoder::straight(g, set, out, &log) {
                Ok(e) => return Ok(e),
                Err((o, why)) => {
                    out = o;
                    if let Some(e) = why {
                        log(format!("Direct encoding isn't possible ({e}), so Windows does it"));
                    }
                }
            }
        }
        unsafe {
            let (mut token, mut mgr) = (0, None);
            MFCreateDXGIDeviceManager(&mut token, &mut mgr)?;
            let mgr = mgr.unwrap();
            mgr.ResetDevice(&g.dev, token)?;
            let mut found = None;
            if set.hardware {
                for (name, a) in hardware(set.codec) {
                    match a.ActivateObject::<IMFTransform>().and_then(|t| setup(t, &mgr, &set, true)) {
                        Ok(m) => {
                            found = Some((name, m, false));
                            break;
                        }
                        // On PCs with two graphics chips, the other chip's encoder refuses this device.
                        Err(e) => log(format!("{name} can't be used here: {}", e.message())),
                    }
                }
                if found.is_none() && set.codec != Codec::H264 {
                    return Err(windows::core::Error::new(E_NOTIMPL, format!("This graphics card can't make {}", set.codec.name())));
                }
                if found.is_none() {
                    log("No graphics card encoder works here, so the processor is making the video".into());
                }
            }
            let (name, mft, cpu) = match found {
                Some(f) => f,
                None => {
                    let t: IMFTransform = CoCreateInstance(&CLSID_MSH264EncoderMFT, None, CLSCTX_INPROC_SERVER)?;
                    ("Processor (Microsoft H.264)".to_string(), setup(t, &mgr, &set, false)?, true)
                }
            };
            let conv = Converter::new(g, Some(&mgr), set, cpu)?;
            let (tx, rx) = sync_channel(6);
            let (want_key, skipped, failed) = (Arc::new(AtomicBool::new(true)), Arc::new(AtomicU32::new(0)), Arc::new(AtomicBool::new(false)));
            let rate = Arc::new(AtomicU32::new(set.kbps));
            let order = Arc::new(Mutex::new(Order::new(if set.bframes > 0 { 2_000_000 / set.fps as u64 } else { 0 })));
            let o2 = order.clone();
            let (k, f, r) = (want_key.clone(), failed.clone(), rate.clone());
            let thread = std::thread::Builder::new()
                .name("encoder".into())
                .spawn(move || {
                    let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                    if let Err(e) = mft.run(set.codec, rx, k, r, o2, out) {
                        log(format!("The video encoder stopped: {} ({:?})", e.message(), e.code()));
                        f.store(true, Relaxed);
                    }
                })
                .map_err(|_| windows::core::Error::from(E_NOTIMPL))?;
            Ok(Encoder { set, name, direct: false, way: Some(Way::Windows(tx)), thread: Some(thread), conv, want_key, rate, order, skipped, failed })
        }
    }

    /// Hand over a finished picture. Never waits: if the encoder is behind, the frame is skipped.
    pub fn frame(&self, g: &Gpu, pic: &Target, us: u64) -> Result<()> {
        if let Some(Way::Direct(tx, textures, free)) = &self.way {
            let Some(i) = free.lock().unwrap().pop() else {
                self.skipped.fetch_add(1, Relaxed);
                return Ok(());
            };
            if let Err(e) = self.conv.blit(pic, &textures[i], 0) {
                free.lock().unwrap().push(i);
                return Err(e);
            }
            unsafe { g.ctx.Flush() }; // so the graphics card starts on it now
            let mut o = self.order.lock().unwrap();
            if tx.try_send((i, us)).is_ok() {
                o.put(us);
            }
            return Ok(());
        }
        let Some(s) = self.conv.sample(g, pic)? else {
            self.skipped.fetch_add(1, Relaxed);
            return Ok(());
        };
        unsafe {
            s.SetSampleTime(us as i64 * 10)?;
            s.SetSampleDuration(10_000_000 / self.set.fps as i64)?;
        }
        // Noted first: the encoder may be done with it before this returns.
        let mut o = self.order.lock().unwrap();
        let Some(Way::Windows(tx)) = &self.way else { return Ok(()) };
        match tx.try_send(Send2(s)) {
            Err(TrySendError::Full(_)) => {
                self.skipped.fetch_add(1, Relaxed);
            }
            _ => o.put(us),
        }
        Ok(())
    }
    /// Ask for a keyframe now, so a new recording or stream starts right away.
    pub fn key(&self) {
        self.want_key.store(true, Relaxed);
    }
    pub fn set_rate(&self, kbps: u32) {
        self.rate.store(kbps, Relaxed);
    }
    pub fn failed(&self) -> bool {
        self.failed.load(Relaxed)
    }
    /// It failed. If this was the direct way, use Windows' from now on. Says whether there's still that to try.
    pub fn give_up(&self) -> bool {
        if self.direct {
            OFF.store(true, Relaxed);
        }
        self.direct
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        // The textures outlive the thread, because the driver may still be reading one.
        let _textures = match self.way.take() {
            Some(Way::Direct(tx, t, _)) => {
                drop(tx);
                Some(t)
            }
            _ => None,
        }; // the thread finishes what it has, then stops
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
