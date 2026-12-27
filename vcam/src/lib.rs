//! The virtual camera. Programs such as Discord, Zoom and browsers load this DLL and ask it for
//! pictures; it copies them out of memory that Orbyte shares (see `core/src/camera.rs`).
//!
//! It runs inside other people's programs, so it stays small, keeps no files, uses no network, and
//! shows a waiting picture whenever Orbyte isn't sending.
#![cfg(windows)]
#![allow(non_snake_case)]

#[path = "../../core/src/camera.rs"]
#[allow(dead_code)]
mod camera;

use std::ffi::c_void;
use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::BITMAPINFOHEADER;
use windows::Win32::Media::DirectShow::*;
use windows::Win32::Media::IReferenceClock;
use windows::Win32::Media::KernelStreaming::{IKsPropertySet, IKsPropertySet_Impl};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::core::*;

const CLSID: GUID = GUID::from_u128(0x6f1f0a6e_3b57_4c0e_9b1a_0c5d0b7e7a01);
const CLSID_TEXT: &str = "{6F1F0A6E-3B57-4C0E-9B1A-0C5D0B7E7A01}";
const NAME: PCWSTR = w!("Orbyte Camera");
const FRAME: i64 = 10_000_000 / 30;
/// Offered in this order. The first is what most programs take.
const FORMATS: [(i32, i32, bool); 6] = [(1280, 720, true), (1280, 720, false), (1920, 1080, true), (1920, 1080, false), (640, 360, true), (640, 360, false)];

fn bytes((w, h, nv12): (i32, i32, bool)) -> i32 {
    if nv12 { w * h * 3 / 2 } else { w * h * 2 }
}
fn fail<T>(h: HRESULT) -> Result<T> {
    Err(h.into())
}

// ── Media types ──

unsafe fn media_type(f: (i32, i32, bool)) -> Result<AM_MEDIA_TYPE> {
    unsafe {
        let p = CoTaskMemAlloc(size_of::<VIDEOINFOHEADER>()) as *mut VIDEOINFOHEADER;
        if p.is_null() {
            return fail(E_OUTOFMEMORY);
        }
        let size = bytes(f) as u32;
        p.write(VIDEOINFOHEADER {
            dwBitRate: size * 8 * 30,
            AvgTimePerFrame: FRAME,
            bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: f.0, biHeight: f.1, biPlanes: 1, biBitCount: if f.2 { 12 } else { 16 }, biCompression: u32::from_le_bytes(if f.2 { *b"NV12" } else { *b"YUY2" }), biSizeImage: size, ..Default::default() },
            ..Default::default()
        });
        Ok(AM_MEDIA_TYPE { majortype: MEDIATYPE_Video, subtype: if f.2 { MEDIASUBTYPE_NV12 } else { MEDIASUBTYPE_YUY2 }, bFixedSizeSamples: true.into(), bTemporalCompression: false.into(), lSampleSize: size, formattype: FORMAT_VideoInfo, pUnk: ManuallyDrop::new(None), cbFormat: size_of::<VIDEOINFOHEADER>() as u32, pbFormat: p as _ })
    }
}
unsafe fn boxed(f: (i32, i32, bool)) -> Result<*mut AM_MEDIA_TYPE> {
    unsafe {
        let p = CoTaskMemAlloc(size_of::<AM_MEDIA_TYPE>()) as *mut AM_MEDIA_TYPE;
        if p.is_null() {
            return fail(E_OUTOFMEMORY);
        }
        p.write(media_type(f)?);
        Ok(p)
    }
}
/// Which of our formats is this? Fields a program left empty match anything.
unsafe fn which(t: *const AM_MEDIA_TYPE) -> Vec<(i32, i32, bool)> {
    unsafe {
        let Some(t) = t.as_ref() else { return FORMATS.to_vec() };
        let any = |g: GUID, want: GUID| g == GUID::zeroed() || g == want;
        if !any(t.majortype, MEDIATYPE_Video) || !any(t.formattype, FORMAT_VideoInfo) {
            return vec![];
        }
        let size = (t.formattype == FORMAT_VideoInfo && !t.pbFormat.is_null() && t.cbFormat as usize >= size_of::<VIDEOINFOHEADER>()).then(|| (*(t.pbFormat as *const VIDEOINFOHEADER)).bmiHeader).map(|b| (b.biWidth, b.biHeight.abs()));
        FORMATS.into_iter().filter(|f| any(t.subtype, if f.2 { MEDIASUBTYPE_NV12 } else { MEDIASUBTYPE_YUY2 }) && size.is_none_or(|s| s == (f.0, f.1))).collect()
    }
}

// ── The pictures ──

/// Orbyte's shared memory, opened again whenever Orbyte restarts.
struct Source {
    map: Option<(HANDLE, MEMORY_MAPPED_VIEW_ADDRESS, camera::Shared)>,
    tried: Option<Instant>,
    nv12: Vec<u8>,
    n: u64,
}
impl Source {
    fn close(&mut self) {
        if let Some((h, v, _)) = self.map.take() {
            unsafe {
                let _ = UnmapViewOfFile(v);
                let _ = CloseHandle(h);
            }
        }
    }
    fn draw(&mut self, out: &mut [u8], f: (i32, i32, bool)) {
        let (w, h) = (f.0 as usize, f.1 as usize);
        self.nv12.resize(w * h * 3 / 2, 0);
        self.n += 1;
        let now = unsafe { GetTickCount64() };
        if self.map.is_none() && self.tried.is_none_or(|t| t.elapsed() > Duration::from_secs(1)) {
            self.tried = Some(Instant::now());
            unsafe {
                if let Ok(m) = OpenFileMappingW(FILE_MAP_READ.0, false, &HSTRING::from(camera::NAME)) {
                    let v = MapViewOfFile(m, FILE_MAP_READ, 0, 0, camera::BYTES);
                    if v.Value.is_null() {
                        let _ = CloseHandle(m);
                    } else {
                        self.map = Some((m, v, camera::Shared::over(v.Value as _)));
                    }
                }
            }
        }
        let got = self.map.as_ref().is_some_and(|m| m.2.read(&mut self.nv12, w, h, now));
        if !got {
            camera::waiting(&mut self.nv12, w, h, self.n);
            if self.n % 60 == 0 {
                self.close(); // Orbyte may have closed; look for new memory
            }
        }
        if f.2 { out.copy_from_slice(&self.nv12) } else { camera::nv12_to_yuy2(&self.nv12, w, h, out) }
    }
}
impl Drop for Source {
    fn drop(&mut self) {
        self.close();
    }
}

// ── The filter and its one pin ──

#[derive(Default)]
struct Inner {
    state: FILTER_STATE,
    clock: Option<IReferenceClock>,
    /// The graph owns us, so it's kept without a reference, as DirectShow asks.
    graph: usize,
    name: Vec<u16>,
    set: Option<(i32, i32, bool)>,
    now: Option<(i32, i32, bool)>,
    peer: Option<(IPin, IMemInputPin, IMemAllocator)>,
    thread: Option<(Arc<AtomicBool>, std::thread::JoinHandle<()>)>,
}
unsafe impl Send for Inner {} // every object here is free-threaded, as DirectShow requires
#[derive(Default)]
struct Core(Mutex<Inner>);
impl Core {
    fn get(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn start(&self) -> Result<()> {
        let mut i = self.get();
        if i.thread.is_some() {
            return Ok(());
        }
        let (Some((_, to, alloc)), Some(f)) = (&i.peer, i.now) else { return Ok(()) };
        unsafe { alloc.Commit()? };
        let stop = Arc::new(AtomicBool::new(false));
        let job = Job(to.clone(), alloc.clone());
        let s = stop.clone();
        let t = std::thread::Builder::new().name("orbyte camera".into()).spawn(move || job.run(f, &s)).map_err(|_| Error::from(E_FAIL))?;
        i.thread = Some((stop, t));
        Ok(())
    }
    fn stop(&self) {
        let (t, a) = {
            let mut i = self.get();
            (i.thread.take(), i.peer.as_ref().map(|p| p.2.clone()))
        };
        if let Some((stop, t)) = t {
            stop.store(true, Relaxed);
            if let Some(a) = a {
                let _ = unsafe { a.Decommit() }; // wakes the thread if it waits for a buffer
            }
            let _ = t.join();
        }
    }
}

struct Job(IMemInputPin, IMemAllocator);
unsafe impl Send for Job {}
impl Job {
    fn run(self, f: (i32, i32, bool), stop: &AtomicBool) {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let mut src = Source { map: None, tried: None, nv12: vec![], n: 0 };
            let t0 = Instant::now();
            let mut n = 0i64;
            while !stop.load(Relaxed) {
                std::thread::sleep((t0 + Duration::from_nanos((n * FRAME * 100) as u64)).saturating_duration_since(Instant::now()));
                let mut s = None;
                if self.1.GetBuffer(&mut s, None, None, 0).is_err() {
                    break;
                }
                let Some(s) = s else { break };
                let size = bytes(f);
                match s.GetPointer() {
                    Ok(p) if !p.is_null() && s.GetSize() >= size => src.draw(std::slice::from_raw_parts_mut(p, size as usize), f),
                    _ => break,
                }
                let (a, b) = (n * FRAME, (n + 1) * FRAME);
                let _ = s.SetActualDataLength(size);
                let _ = s.SetTime(Some(&a), Some(&b));
                let _ = s.SetSyncPoint(true);
                let _ = s.SetDiscontinuity(n == 0);
                if self.0.Receive(&s).is_err() {
                    // Not ready or flushing: try again shortly instead of giving up.
                    std::thread::sleep(Duration::from_millis(20));
                }
                // Behind by a lot, for example after sleep: carry on from now.
                n = (n + 1).max((t0.elapsed().as_nanos() / 100) as i64 / FRAME - 2);
            }
            drop(self);
            CoUninitialize();
        }
    }
}

#[implement(IBaseFilter)]
struct Filter {
    core: Arc<Core>,
    pin: Mutex<Option<IPin>>,
}
impl Filter {
    fn create() -> Result<IBaseFilter> {
        let core = Arc::new(Core::default());
        let f = ComObject::new(Filter { core: core.clone(), pin: Mutex::new(None) });
        let me: IBaseFilter = f.to_interface();
        let pin: IPin = Pin { core, filter: me.downgrade()? }.into();
        *f.pin.lock().map_err(|_| Error::from(E_FAIL))? = Some(pin);
        Ok(me)
    }
    fn pin(&self) -> Result<IPin> {
        self.pin.lock().ok().and_then(|p| p.clone()).ok_or(E_FAIL.into())
    }
}
impl Drop for Filter {
    fn drop(&mut self) {
        self.core.stop();
    }
}
impl IPersist_Impl for Filter_Impl {
    fn GetClassID(&self) -> Result<GUID> {
        Ok(CLSID)
    }
}
impl IMediaFilter_Impl for Filter_Impl {
    fn Stop(&self) -> Result<()> {
        self.core.stop();
        self.core.get().state = State_Stopped;
        Ok(())
    }
    fn Pause(&self) -> Result<()> {
        self.core.start()?;
        self.core.get().state = State_Paused;
        Ok(())
    }
    fn Run(&self, _: i64) -> Result<()> {
        self.core.start()?;
        self.core.get().state = State_Running;
        Ok(())
    }
    fn GetState(&self, _: u32) -> Result<FILTER_STATE> {
        Ok(self.core.get().state)
    }
    fn SetSyncSource(&self, c: Ref<IReferenceClock>) -> Result<()> {
        self.core.get().clock = c.cloned();
        Ok(())
    }
    fn GetSyncSource(&self) -> Result<IReferenceClock> {
        self.core.get().clock.clone().ok_or(Error::empty())
    }
}
impl IBaseFilter_Impl for Filter_Impl {
    fn EnumPins(&self) -> Result<IEnumPins> {
        Ok(Pins { pin: self.pin()?, at: AtomicBool::new(false) }.into())
    }
    fn FindPin(&self, id: &PCWSTR) -> Result<IPin> {
        if !id.is_null() && unsafe { id.to_string() }.is_ok_and(|s| s == "Capture") { self.pin() } else { fail(HRESULT(0x80040216_u32 as _)) }
    }
    fn QueryFilterInfo(&self, p: *mut FILTER_INFO) -> Result<()> {
        if p.is_null() {
            return fail(E_POINTER);
        }
        let i = self.core.get();
        let mut n = [0u16; 128];
        for (a, b) in n[..127].iter_mut().zip(&i.name) {
            *a = *b;
        }
        unsafe {
            let raw = i.graph as *mut c_void;
            p.write(FILTER_INFO { achName: n, pGraph: ManuallyDrop::new(IFilterGraph::from_raw_borrowed(&raw).cloned()) });
        }
        Ok(())
    }
    fn JoinFilterGraph(&self, g: Ref<IFilterGraph>, name: &PCWSTR) -> Result<()> {
        let mut i = self.core.get();
        i.graph = g.as_ref().map_or(0, |g| g.as_raw() as usize);
        i.name = if name.is_null() { vec![] } else { unsafe { name.as_wide() }.to_vec() };
        Ok(())
    }
    fn QueryVendorInfo(&self) -> Result<PWSTR> {
        fail(E_NOTIMPL)
    }
}

#[implement(IPin, IAMStreamConfig, IKsPropertySet)]
struct Pin {
    core: Arc<Core>,
    filter: Weak<IBaseFilter>,
}
impl Pin_Impl {
    fn try_with(&self, peer: &IPin, f: (i32, i32, bool)) -> Result<()> {
        unsafe {
            let t = media_type(f)?;
            let r = (|| {
                let me: IPin = self.to_interface();
                peer.ReceiveConnection(&me, &t)?;
                let agree = || {
                    let to: IMemInputPin = peer.cast()?;
                    let a = to.GetAllocator().or_else(|_| CoCreateInstance::<_, IMemAllocator>(&CLSID_MemoryAllocator, None, CLSCTX_INPROC_SERVER))?;
                    let got = a.SetProperties(&ALLOCATOR_PROPERTIES { cBuffers: 3, cbBuffer: bytes(f), cbAlign: 1, cbPrefix: 0 })?;
                    if got.cbBuffer < bytes(f) {
                        return fail(E_FAIL);
                    }
                    to.NotifyAllocator(&a, false)?;
                    Ok((to, a))
                };
                match agree() {
                    Ok((to, a)) => {
                        let mut i = self.core.get();
                        (i.peer, i.now) = (Some((peer.clone(), to, a)), Some(f));
                        Ok(())
                    }
                    Err(e) => {
                        let _ = peer.Disconnect();
                        Err(e)
                    }
                }
            })();
            CoTaskMemFree(Some(t.pbFormat as _));
            r
        }
    }
}
impl IPin_Impl for Pin_Impl {
    fn Connect(&self, peer: Ref<IPin>, t: *const AM_MEDIA_TYPE) -> Result<()> {
        let peer = peer.ok()?;
        let set = {
            let i = self.core.get();
            if i.peer.is_some() {
                return fail(VFW_E_ALREADY_CONNECTED);
            }
            if i.state != State_Stopped {
                return fail(HRESULT(0x80040224_u32 as _)); // only while stopped
            }
            i.set
        };
        let mut list = unsafe { which(t) };
        if let Some(s) = set {
            list.retain(|f| *f == s);
        }
        for f in list {
            if self.try_with(peer, f).is_ok() {
                return Ok(());
            }
        }
        fail(VFW_E_NO_ACCEPTABLE_TYPES)
    }
    fn ReceiveConnection(&self, _: Ref<IPin>, _: *const AM_MEDIA_TYPE) -> Result<()> {
        fail(E_UNEXPECTED)
    }
    fn Disconnect(&self) -> Result<()> {
        self.core.stop();
        let old = {
            let mut i = self.core.get();
            i.now = None;
            i.peer.take()
        };
        drop(old);
        Ok(())
    }
    fn ConnectedTo(&self) -> Result<IPin> {
        self.core.get().peer.as_ref().map(|p| p.0.clone()).ok_or(VFW_E_NOT_CONNECTED.into())
    }
    fn ConnectionMediaType(&self, p: *mut AM_MEDIA_TYPE) -> Result<()> {
        if p.is_null() {
            return fail(E_POINTER);
        }
        let f = self.core.get().now;
        unsafe {
            match f {
                Some(f) => p.write(media_type(f)?),
                None => {
                    p.write_bytes(0, 1);
                    return fail(VFW_E_NOT_CONNECTED);
                }
            }
        }
        Ok(())
    }
    fn QueryPinInfo(&self, p: *mut PIN_INFO) -> Result<()> {
        if p.is_null() {
            return fail(E_POINTER);
        }
        let mut n = [0u16; 128];
        for (a, b) in n.iter_mut().zip("Capture".encode_utf16()) {
            *a = b;
        }
        unsafe { p.write(PIN_INFO { pFilter: ManuallyDrop::new(self.filter.upgrade()), dir: PINDIR_OUTPUT, achName: n }) };
        Ok(())
    }
    fn QueryDirection(&self) -> Result<PIN_DIRECTION> {
        Ok(PINDIR_OUTPUT)
    }
    fn QueryId(&self) -> Result<PWSTR> {
        let t: Vec<u16> = "Capture\0".encode_utf16().collect();
        unsafe {
            let p = CoTaskMemAlloc(t.len() * 2) as *mut u16;
            if p.is_null() {
                return fail(E_OUTOFMEMORY);
            }
            std::ptr::copy_nonoverlapping(t.as_ptr(), p, t.len());
            Ok(PWSTR(p))
        }
    }
    fn QueryAccept(&self, t: *const AM_MEDIA_TYPE) -> HRESULT {
        if t.is_null() {
            E_POINTER
        } else if unsafe { which(t) }.is_empty() {
            S_FALSE
        } else {
            S_OK
        }
    }
    fn EnumMediaTypes(&self) -> Result<IEnumMediaTypes> {
        let set = self.core.get().set;
        Ok(Types { list: set.map_or(FORMATS.to_vec(), |s| vec![s]), at: Mutex::new(0) }.into())
    }
    fn QueryInternalConnections(&self, _: OutRef<IPin>, _: *mut u32) -> Result<()> {
        fail(E_NOTIMPL)
    }
    fn EndOfStream(&self) -> Result<()> {
        fail(E_UNEXPECTED)
    }
    fn BeginFlush(&self) -> Result<()> {
        fail(E_UNEXPECTED)
    }
    fn EndFlush(&self) -> Result<()> {
        fail(E_UNEXPECTED)
    }
    fn NewSegment(&self, _: i64, _: i64, _: f64) -> Result<()> {
        Ok(())
    }
}
impl IAMStreamConfig_Impl for Pin_Impl {
    fn SetFormat(&self, t: *const AM_MEDIA_TYPE) -> Result<()> {
        let f = if t.is_null() { None } else { Some(*unsafe { which(t) }.first().ok_or(Error::from(VFW_E_TYPE_NOT_ACCEPTED))?) };
        let mut i = self.core.get();
        if i.state != State_Stopped {
            return fail(HRESULT(0x80040224_u32 as _));
        }
        i.set = f;
        Ok(())
    }
    fn GetFormat(&self) -> Result<*mut AM_MEDIA_TYPE> {
        let f = {
            let i = self.core.get();
            i.now.or(i.set).unwrap_or(FORMATS[0])
        };
        unsafe { boxed(f) }
    }
    fn GetNumberOfCapabilities(&self, n: *mut i32, size: *mut i32) -> Result<()> {
        if n.is_null() || size.is_null() {
            return fail(E_POINTER);
        }
        unsafe {
            *n = FORMATS.len() as i32;
            *size = size_of::<VIDEO_STREAM_CONFIG_CAPS>() as i32;
        }
        Ok(())
    }
    fn GetStreamCaps(&self, i: i32, t: *mut *mut AM_MEDIA_TYPE, caps: *mut u8) -> Result<()> {
        if t.is_null() || caps.is_null() || i < 0 {
            return fail(E_INVALIDARG);
        }
        let Some(&f) = FORMATS.get(i as usize) else { return fail(E_INVALIDARG) };
        let s = SIZE { cx: f.0, cy: f.1 };
        let bits = bytes(f) * 8 * 30;
        unsafe {
            *t = boxed(f)?;
            (caps as *mut VIDEO_STREAM_CONFIG_CAPS).write_unaligned(VIDEO_STREAM_CONFIG_CAPS { guid: FORMAT_VideoInfo, InputSize: s, MinCroppingSize: s, MaxCroppingSize: s, CropGranularityX: 1, CropGranularityY: 1, CropAlignX: 1, CropAlignY: 1, MinOutputSize: s, MaxOutputSize: s, OutputGranularityX: 1, OutputGranularityY: 1, MinFrameInterval: FRAME, MaxFrameInterval: FRAME, MinBitsPerSecond: bits, MaxBitsPerSecond: bits, ..Default::default() });
        }
        Ok(())
    }
}
/// Programs look for the "capture" pin this way.
impl IKsPropertySet_Impl for Pin_Impl {
    fn Set(&self, _: *const GUID, _: u32, _: *const c_void, _: u32, _: *const c_void, _: u32) -> Result<()> {
        fail(E_NOTIMPL)
    }
    fn Get(&self, set: *const GUID, id: u32, _: *const c_void, _: u32, out: *mut c_void, size: u32, back: *mut u32) -> Result<()> {
        unsafe {
            if set.is_null() || *set != AMPROPSETID_Pin {
                return fail(HRESULT(0x80070492_u32 as _));
            }
            if id != AMPROPERTY_PIN_CATEGORY.0 as u32 {
                return fail(HRESULT(0x80070490_u32 as _));
            }
            if !back.is_null() {
                *back = size_of::<GUID>() as u32;
            }
            if !out.is_null() {
                if (size as usize) < size_of::<GUID>() {
                    return fail(E_UNEXPECTED);
                }
                (out as *mut GUID).write_unaligned(PIN_CATEGORY_CAPTURE);
            }
        }
        Ok(())
    }
    fn QuerySupported(&self, set: *const GUID, id: u32) -> Result<u32> {
        if set.is_null() || unsafe { *set } != AMPROPSETID_Pin {
            return fail(HRESULT(0x80070492_u32 as _));
        }
        if id == AMPROPERTY_PIN_CATEGORY.0 as u32 { Ok(1) } else { fail(HRESULT(0x80070490_u32 as _)) }
    }
}

#[implement(IEnumPins)]
struct Pins {
    pin: IPin,
    at: AtomicBool,
}
impl IEnumPins_Impl for Pins_Impl {
    fn Next(&self, n: u32, out: *mut Option<IPin>, got: *mut u32) -> HRESULT {
        let give = n > 0 && !out.is_null() && !self.at.swap(true, Relaxed);
        unsafe {
            if give {
                out.write(Some(self.pin.clone()));
            }
            if !got.is_null() {
                *got = give as u32;
            }
        }
        if give && n == 1 { S_OK } else { S_FALSE }
    }
    fn Skip(&self, n: u32) -> Result<()> {
        if n > 0 {
            self.at.store(true, Relaxed);
        }
        Ok(())
    }
    fn Reset(&self) -> Result<()> {
        self.at.store(false, Relaxed);
        Ok(())
    }
    fn Clone(&self) -> Result<IEnumPins> {
        Ok(Pins { pin: self.pin.clone(), at: AtomicBool::new(self.at.load(Relaxed)) }.into())
    }
}
#[implement(IEnumMediaTypes)]
struct Types {
    list: Vec<(i32, i32, bool)>,
    at: Mutex<usize>,
}
impl IEnumMediaTypes_Impl for Types_Impl {
    fn Next(&self, n: u32, out: *mut *mut AM_MEDIA_TYPE, got: *mut u32) -> HRESULT {
        if out.is_null() {
            return E_POINTER;
        }
        let Ok(mut at) = self.at.lock() else { return E_FAIL };
        let mut k = 0;
        while k < n {
            let Some(&f) = self.list.get(*at) else { break };
            match unsafe { boxed(f) } {
                Ok(p) => unsafe { out.add(k as usize).write(p) },
                Err(e) => return e.code(),
            }
            (k, *at) = (k + 1, *at + 1);
        }
        if !got.is_null() {
            unsafe { *got = k };
        }
        if k == n { S_OK } else { S_FALSE }
    }
    fn Skip(&self, n: u32) -> Result<()> {
        if let Ok(mut a) = self.at.lock() {
            *a = a.saturating_add(n as usize).min(self.list.len());
        }
        Ok(())
    }
    fn Reset(&self) -> Result<()> {
        if let Ok(mut a) = self.at.lock() {
            *a = 0;
        }
        Ok(())
    }
    fn Clone(&self) -> Result<IEnumMediaTypes> {
        let at = self.at.lock().map_or(0, |a| *a);
        Ok(Types { list: self.list.clone(), at: Mutex::new(at) }.into())
    }
}

// ── What Windows calls ──

#[implement(IClassFactory)]
struct Factory;
impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(&self, outer: Ref<IUnknown>, id: *const GUID, out: *mut *mut c_void) -> Result<()> {
        if out.is_null() || id.is_null() {
            return fail(E_POINTER);
        }
        unsafe { *out = std::ptr::null_mut() };
        if !outer.is_null() {
            return fail(CLASS_E_NOAGGREGATION);
        }
        let f = Filter::create()?;
        unsafe { f.query(id, out).ok() }
    }
    fn LockServer(&self, _: BOOL) -> Result<()> {
        Ok(())
    }
}

static MODULE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[unsafe(no_mangle)]
extern "system" fn DllMain(m: HMODULE, why: u32, _: *const c_void) -> BOOL {
    if why == 1 {
        MODULE.store(m.0 as usize, Relaxed);
    }
    true.into()
}
#[unsafe(no_mangle)]
extern "system" fn DllGetClassObject(class: *const GUID, id: *const GUID, out: *mut *mut c_void) -> HRESULT {
    unsafe {
        if class.is_null() || id.is_null() || out.is_null() {
            return E_POINTER;
        }
        *out = std::ptr::null_mut();
        if *class != CLSID {
            return CLASS_E_CLASSNOTAVAILABLE;
        }
        IClassFactory::from(Factory).query(id, out)
    }
}
/// Staying loaded is always safe; leaving while a program still holds a pin isn't.
#[unsafe(no_mangle)]
extern "system" fn DllCanUnloadNow() -> HRESULT {
    S_FALSE
}

fn key(path: &str, name: PCWSTR, value: &str) -> Result<()> {
    unsafe {
        let mut k = HKEY::default();
        RegCreateKeyExW(HKEY_LOCAL_MACHINE, &HSTRING::from(path), None, None, REG_OPTION_NON_VOLATILE, KEY_WRITE, None, &mut k, None).ok()?;
        let v: Vec<u8> = value.encode_utf16().chain([0]).flat_map(|c| c.to_le_bytes()).collect();
        let r = RegSetValueExW(k, name, None, REG_SZ, Some(&v)).ok();
        let _ = RegCloseKey(k);
        r
    }
}
fn mapper() -> Result<IFilterMapper2> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        CoCreateInstance(&CLSID_FilterMapper2, None, CLSCTX_INPROC_SERVER)
    }
}
/// Adds the camera for everyone on this PC. Needs administrator rights.
#[unsafe(no_mangle)]
extern "system" fn DllRegisterServer() -> HRESULT {
    let go = || -> Result<()> {
        let mut b = [0u16; 1024];
        let n = unsafe { GetModuleFileNameW(Some(HMODULE(MODULE.load(Relaxed) as _)), &mut b) } as usize;
        let root = format!("SOFTWARE\\Classes\\CLSID\\{CLSID_TEXT}");
        key(&root, PCWSTR::null(), "Orbyte Camera")?;
        key(&format!("{root}\\InprocServer32"), PCWSTR::null(), &String::from_utf16_lossy(&b[..n]))?;
        key(&format!("{root}\\InprocServer32"), w!("ThreadingModel"), "Both")?;
        let (major, minor) = (MEDIATYPE_Video, MEDIASUBTYPE_NV12);
        let types = REGPINTYPES { clsMajorType: &major, clsMinorType: &minor };
        let mut label: Vec<u16> = "Capture\0".encode_utf16().collect();
        let pins = REGFILTERPINS { strName: PWSTR(label.as_mut_ptr()), bRendered: false.into(), bOutput: true.into(), bZero: false.into(), bMany: false.into(), clsConnectsToFilter: std::ptr::null(), strConnectsToPin: PCWSTR::null(), nMediaTypes: 1, lpMediaType: &types };
        // merit "do not use" keeps it out of ordinary video playback
        let reg = REGFILTER2 { dwVersion: 1, dwMerit: 0x20_0000, Anonymous: REGFILTER2_0 { Anonymous1: REGFILTER2_0_0 { cPins: 1, rgPins: &pins } } };
        unsafe { mapper()?.RegisterFilter(&CLSID, NAME, None, &CLSID_VideoInputDeviceCategory, &HSTRING::from(CLSID_TEXT), &reg) }
    };
    go().map_or_else(|e| e.code(), |_| S_OK)
}
#[unsafe(no_mangle)]
extern "system" fn DllUnregisterServer() -> HRESULT {
    unsafe {
        let r = mapper().and_then(|m| m.UnregisterFilter(&CLSID_VideoInputDeviceCategory, &HSTRING::from(CLSID_TEXT), &CLSID));
        let _ = RegDeleteTreeW(HKEY_LOCAL_MACHINE, &HSTRING::from(format!("SOFTWARE\\Classes\\CLSID\\{CLSID_TEXT}")));
        r.map_or_else(|e| e.code(), |_| S_OK)
    }
}
