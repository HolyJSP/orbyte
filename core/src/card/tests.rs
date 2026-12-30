//! Pretend NVIDIA and AMD drivers. They check every version, order of calls and use of a texture, and give
//! back real H.264 pictures, so everything after them sees what it would on a real card.
use super::amd_api::*;
use super::nv_api::*;
use super::*;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::mem::zeroed;
use std::sync::mpsc::sync_channel;

const SPS: [u8; 10] = [0x67, 0x64, 0, 0x2a, 0xac, 0xd9, 0x40, 0x78, 2, 0x27];
const PPS: [u8; 5] = [0x68, 0xeb, 0xe3, 0xcb, 0x22];
fn picture(us: u64, key: bool, kind: u8, heads: bool) -> Vec<u8> {
    let mut d = vec![];
    let mut nal = |b: &[u8]| {
        d.extend([0, 0, 0, 1]);
        d.extend(b);
    };
    if key && heads {
        nal(&SPS);
        nal(&PPS);
    }
    let mut b = vec![if key { 0x65 } else { 0x41 }, kind];
    b.extend((us as u32 | 0x0101_0101).to_be_bytes());
    nal(&b);
    d
}

#[derive(Default)]
struct Fake {
    bmax: i32,
    b: i32,
    gop: u32,
    n: u32,
    open: bool,
    ready: bool,
    kbps: Vec<u32>,
    preset: u32,
    aq: (u32, u32, u32),
    regs: Vec<usize>,
    outs: HashMap<usize, Option<(u64, Vec<u8>)>>,
    mapped: Vec<usize>,
    /// Handed in: time, key, output, texture.
    waiting: Vec<(u64, bool, usize, usize)>,
    due: VecDeque<usize>,
    locked: Option<(usize, Vec<u8>)>,
    ended: bool,
    closed: bool,
    fail_at: u32,
    keys: Vec<u64>,
}
thread_local!(static F: RefCell<Fake> = RefCell::default());
// The encoder's thread takes the pretend card with it, so tests run everything on one thread.
fn f<R>(g: impl FnOnce(&mut Fake) -> R) -> R {
    F.with(|f| g(&mut f.borrow_mut()))
}
const ENC: usize = 0x5000;
fn v(n: u32, top: bool) -> u32 {
    12 | 1 << 24 | n << 16 | 7 << 28 | (top as u32) << 31
}

mod nv {
    use super::*;
    type E = *mut c_void;
    pub unsafe extern "C" fn create(l: *mut NV_ENCODE_API_FUNCTION_LIST) -> NVENCSTATUS {
        unsafe {
            assert_eq!((*l).version, v(2, false));
            let l = &mut *l;
            l.nvEncOpenEncodeSessionEx = Some(open);
            l.nvEncGetEncodeGUIDCount = Some(count);
            l.nvEncGetEncodeGUIDs = Some(guids);
            l.nvEncGetEncodeCaps = Some(caps);
            l.nvEncGetEncodePresetConfigEx = Some(preset);
            l.nvEncInitializeEncoder = Some(init);
            l.nvEncRegisterResource = Some(register);
            l.nvEncUnregisterResource = Some(unregister);
            l.nvEncCreateBitstreamBuffer = Some(buffer);
            l.nvEncDestroyBitstreamBuffer = Some(unbuffer);
            l.nvEncMapInputResource = Some(map);
            l.nvEncUnmapInputResource = Some(unmap);
            l.nvEncEncodePicture = Some(encode);
            l.nvEncLockBitstream = Some(lock);
            l.nvEncUnlockBitstream = Some(unlock);
            l.nvEncReconfigureEncoder = Some(again);
            l.nvEncDestroyEncoder = Some(destroy);
            l.nvEncGetLastErrorString = Some(why);
        }
        0
    }
    unsafe extern "C" fn why(_: E) -> *const std::os::raw::c_char {
        c"made to fail".as_ptr()
    }
    unsafe extern "C" fn open(p: *mut NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS, e: *mut E) -> NVENCSTATUS {
        unsafe {
            assert_eq!(((*p).version, (*p).apiVersion, (*p).deviceType, (*p).device as usize), (v(1, false), 12 | 1 << 24, 0, 77));
            *e = ENC as E;
        }
        f(|f| f.open = true);
        0
    }
    unsafe extern "C" fn count(e: E, n: *mut u32) -> NVENCSTATUS {
        assert_eq!(e as usize, ENC);
        unsafe { *n = 2 };
        0
    }
    unsafe extern "C" fn guids(_: E, l: *mut GUID, max: u32, n: *mut u32) -> NVENCSTATUS {
        assert_eq!(max, 2);
        unsafe {
            *l = NV_ENC_CODEC_H264_GUID;
            *l.add(1) = NV_ENC_CODEC_HEVC_GUID;
            *n = 2;
        }
        0
    }
    unsafe extern "C" fn caps(_: E, _: GUID, p: *mut NV_ENC_CAPS_PARAM, out: *mut i32) -> NVENCSTATUS {
        unsafe {
            assert_eq!((*p).version, v(1, false));
            *out = match (*p).capsToQuery {
                NV_ENC_CAPS_NUM_MAX_BFRAMES => f(|f| f.bmax),
                NV_ENC_CAPS_WIDTH_MAX | NV_ENC_CAPS_HEIGHT_MAX => 4096,
                _ => 1,
            };
        }
        0
    }
    unsafe extern "C" fn preset(_: E, _: GUID, g: GUID, t: NV_ENC_TUNING_INFO, p: *mut NV_ENC_PRESET_CONFIG) -> NVENCSTATUS {
        unsafe {
            assert_eq!(((*p).version, (*p).presetCfg.version, t), (v(4, true), v(8, true), 1));
            (*p).presetCfg.encodeCodecConfig.h264Config.useBFramesAsRef = 2;
        }
        f(|f| f.preset = g.Data1);
        0
    }
    unsafe extern "C" fn init(_: E, p: *mut NV_ENC_INITIALIZE_PARAMS) -> NVENCSTATUS {
        unsafe {
            let (p, c) = (&*p, &*(*p).encodeConfig);
            assert_eq!((p.version, p.encodeWidth, p.encodeHeight, p.darWidth, p.frameRateNum, p.frameRateDen, p.enablePTD, p.enableEncodeAsync), (v(6, true), 1920, 1080, 1920, 60, 1, 1, 0));
            assert_eq!((c.version, c.rcParams.rateControlMode, c.rcParams.averageBitRate, c.rcParams.vbvBufferSize), (v(8, true), 2, 6_000_000, 6_000_000));
            let h = &c.encodeCodecConfig.h264Config;
            assert_eq!((h.repeatSPSPPS(), h.idrPeriod, h.chromaFormatIDC, h.h264VUIParameters.colourMatrix, h.h264VUIParameters.videoFullRangeFlag), (1, c.gopLength, 1, 1, 0));
            assert_eq!(h.useBFramesAsRef == 0, c.frameIntervalP < 3);
            assert_eq!(c.rcParams.enableLookahead(), 0);
            f(|f| {
                (f.b, f.gop, f.ready) = (c.frameIntervalP - 1, c.gopLength, true);
                f.aq = (c.rcParams.enableAQ(), c.rcParams.enableTemporalAQ(), c.rcParams.multiPass as u32);
                assert!(f.b <= f.bmax);
            });
        }
        0
    }
    unsafe extern "C" fn register(_: E, r: *mut NV_ENC_REGISTER_RESOURCE) -> NVENCSTATUS {
        unsafe {
            assert_eq!(((*r).version, (*r).width, (*r).height, (*r).bufferFormat, (*r).resourceType), (v(4, false), 1920, 1080, 1, 0));
            let t = (*r).resourceToRegister as usize;
            f(|f| {
                assert!(f.ready && !f.regs.contains(&t));
                f.regs.push(t);
            });
            (*r).registeredResource = (t + 0x1000) as E;
        }
        0
    }
    unsafe extern "C" fn unregister(_: E, r: E) -> NVENCSTATUS {
        f(|f| {
            assert!(f.mapped.is_empty(), "still mapped");
            f.regs.retain(|x| x + 0x1000 != r as usize);
        });
        0
    }
    unsafe extern "C" fn buffer(_: E, b: *mut NV_ENC_CREATE_BITSTREAM_BUFFER) -> NVENCSTATUS {
        unsafe {
            assert_eq!((*b).version, v(1, false));
            let id = f(|f| {
                let id = 0x9000 + f.outs.len();
                f.outs.insert(id, None);
                id
            });
            (*b).bitstreamBuffer = id as E;
        }
        0
    }
    unsafe extern "C" fn unbuffer(_: E, b: E) -> NVENCSTATUS {
        f(|f| assert!(f.outs.remove(&(b as usize)).is_some()));
        0
    }
    unsafe extern "C" fn map(_: E, m: *mut NV_ENC_MAP_INPUT_RESOURCE) -> NVENCSTATUS {
        unsafe {
            let t = (*m).registeredResource as usize - 0x1000;
            f(|f| {
                assert!((*m).version == v(4, false) && f.regs.contains(&t) && !f.mapped.contains(&t), "mapped twice");
                f.mapped.push(t);
            });
            ((*m).mappedResource, (*m).mappedBufferFmt) = ((t + 0x2000) as E, 1);
        }
        0
    }
    unsafe extern "C" fn unmap(_: E, m: E) -> NVENCSTATUS {
        f(|f| {
            let i = f.mapped.iter().position(|x| x + 0x2000 == m as usize).expect("not mapped");
            f.mapped.remove(i);
        });
        0
    }
    fn make(f: &mut Fake) {
        // Decoding order: the last one first, then the B-frames it came with. Outputs fill in the order handed in.
        let mut w = std::mem::take(&mut f.waiting);
        let outs: Vec<usize> = w.iter().map(|x| x.2).collect();
        if let Some(last) = w.pop() {
            w.insert(0, last);
        }
        for ((i, p), o) in w.into_iter().enumerate().zip(outs) {
            f.outs.insert(o, Some((p.0, picture(p.0, p.1, (i > 0) as u8, true))));
            f.due.push_back(o);
        }
    }
    unsafe extern "C" fn encode(_: E, p: *mut NV_ENC_PIC_PARAMS) -> NVENCSTATUS {
        let p = unsafe { &*p };
        assert_eq!(p.version, v(6, true));
        f(|f| {
            if p.encodePicFlags == 8 {
                assert!(p.inputBuffer.is_null());
                f.ended = true;
                make(f);
                return 0;
            }
            assert!(!f.ended && p.pictureStruct == 1 && p.bufferFmt == 1);
            let (t, o) = (p.inputBuffer as usize - 0x2000, p.outputBitstream as usize);
            assert!(f.mapped.contains(&t));
            assert!(f.outs[&o].is_none() && !f.waiting.iter().any(|w| w.2 == o), "output used twice");
            if f.fail_at > 0 && f.n + 1 == f.fail_at {
                return 8;
            }
            let key = p.encodePicFlags == 2 || f.n % f.gop == 0;
            f.n = if key { 1 } else { f.n + 1 };
            if key {
                make(f); // nothing leans across a keyframe
                f.keys.push(p.inputTimeStamp);
            }
            f.waiting.push((p.inputTimeStamp, key, o, t));
            if key || f.waiting.len() as i32 > f.b {
                make(f);
                return 0;
            }
            17
        })
    }
    unsafe extern "C" fn lock(_: E, l: *mut NV_ENC_LOCK_BITSTREAM) -> NVENCSTATUS {
        let l = unsafe { &mut *l };
        assert_eq!((l.version, l.doNotWait()), (v(1, true), 0));
        f(|f| {
            assert!(f.locked.is_none());
            assert_eq!(f.due.pop_front(), Some(l.outputBitstream as usize), "out of turn, which would wait forever");
            let (us, d) = f.outs.get_mut(&(l.outputBitstream as usize)).unwrap().take().expect("nothing in it");
            (l.outputTimeStamp, l.bitstreamSizeInBytes, l.bitstreamBufferPtr) = (us, d.len() as u32, d.as_ptr() as _);
            f.locked = Some((l.outputBitstream as usize, d));
        });
        0
    }
    unsafe extern "C" fn unlock(_: E, b: E) -> NVENCSTATUS {
        f(|f| assert_eq!(f.locked.take().map(|l| l.0), Some(b as usize)));
        0
    }
    unsafe extern "C" fn again(_: E, p: *mut NV_ENC_RECONFIGURE_PARAMS) -> NVENCSTATUS {
        unsafe {
            assert_eq!(((*p).version, (*p).reInitEncodeParams.version), (v(1, true), v(6, true)));
            let r = (*(*p).reInitEncodeParams.encodeConfig).rcParams;
            assert_eq!(r.averageBitRate, r.vbvBufferSize);
            f(|f| f.kbps.push(r.averageBitRate / 1000));
        }
        0
    }
    unsafe extern "C" fn destroy(_: E) -> NVENCSTATUS {
        f(|f| {
            assert!(f.regs.is_empty() && f.outs.is_empty() && f.mapped.is_empty() && f.locked.is_none() && !f.closed);
            assert!(f.ended || f.preset == 0 || f.keys.is_empty());
            f.closed = true;
        });
        0
    }
}

fn want(b: u32, effort: Effort) -> Want {
    Want { w: 1920, h: 1080, fps: 60, kbps: 6000, codec: Codec::H264, key_secs: 2, bframes: b, effort }
}
fn textures(n: usize) -> Vec<*mut c_void> {
    (0..n).map(|i| (0x100 + i) as *mut c_void).collect()
}

/// Push `n` pictures through as the app does, and return what came out: when it's sent, when it's shown, key.
fn through(card: Box<dyn Card>, n: u64, key_at: u64, rate_at: u64) -> (Vec<(u64, u64, bool)>, usize) {
    let lead = if card.bframes() > 0 { 2_000_000 / 60 } else { 0 };
    let free = Arc::new(Mutex::new((0..SLOTS).collect::<Vec<_>>()));
    let desk = Desk { key: Arc::new(AtomicBool::new(true)), rate: Arc::new(AtomicU32::new(6000)), free: free.clone(), order: Arc::new(Mutex::new(Order::new(lead))) };
    let (key, rate, order) = (desk.key.clone(), desk.rate.clone(), desk.order.clone());
    let (tx, rx) = sync_channel(SLOTS);
    let feeder = std::thread::spawn(move || {
        for i in 0..n {
            let us = 500_000 + i * 1_000_000 / 60;
            let slot = loop {
                if let Some(s) = free.lock().unwrap().pop() { break s }
                std::thread::yield_now();
            };
            if i == key_at { key.store(true, Relaxed) }
            if i == rate_at { rate.store(3000, Relaxed) }
            order.lock().unwrap().put(us);
            tx.send((slot, us)).unwrap();
            std::thread::sleep(Duration::from_micros(if i == n / 2 { 30_000 } else { 200 })); // one pause in the middle
        }
        free
    });
    let mut out = vec![];
    run(card, Codec::H264, rx, desk, |dts, f| {
        assert!(!f.key || f.config.is_some());
        out.push((dts, dts + f.cts as u64, f.key));
    }).unwrap();
    let free = feeder.join().unwrap();
    let n = free.lock().unwrap().len();
    (out, n)
}
fn right(out: &[(u64, u64, bool)], n: usize) {
    assert_eq!(out.len(), n);
    assert!(out[0].2);
    assert!(out.windows(2).all(|w| w[1].0 > w[0].0), "sending times go backward");
    assert!(out.iter().all(|x| x.1 >= x.0));
    let mut shown: Vec<u64> = out.iter().map(|x| x.1).collect();
    shown.sort();
    let all: Vec<u64> = (0..n as u64).map(|i| 500_000 + i * 1_000_000 / 60).collect();
    assert_eq!(shown, all); // every picture once, at exactly its own time
}

#[test]
fn nvidia_makes_every_picture() {
    for (bmax, b) in [(4, 0), (4, 2), (0, 2), (1, 2)] {
        F.with(|f| *f.borrow_mut() = Fake { bmax, ..Default::default() });
        let c = unsafe { nvidia::Nvidia::open(nv::create, 77 as _, &textures(SLOTS), want(b, Effort::Balanced)) }.unwrap();
        assert_eq!(c.bframes, b.min(bmax as u32));
        let (out, free) = through(Box::new(c), 400, 133, 200);
        right(&out, 400);
        assert_eq!(free, SLOTS, "a texture was lost");
        f(|f| {
            assert!(f.closed);
            assert_eq!(f.kbps, [3000]);
            assert!(f.keys.contains(&(500_000 + 133 * 1_000_000 / 60)), "the keyframe came late: {:?}", f.keys);
            assert_eq!(f.keys.len(), 5); // 0 and 120, the one asked for, then every two seconds from there
        });
    }
}

#[test]
fn nvidia_effort_and_errors() {
    for (e, aq, p) in [(Effort::Light, (0, 0, 0), 0x36850110), (Effort::Balanced, (1, 0, 1), 0x21c6e6b4), (Effort::Best, (1, 1, 1), 0x8e75c279)] {
        F.with(|f| *f.borrow_mut() = Fake { bmax: 2, ..Default::default() });
        drop(unsafe { nvidia::Nvidia::open(nv::create, 77 as _, &textures(2), want(0, e)) }.unwrap());
        f(|f| assert_eq!((f.aq, f.preset, f.closed), (aq, p, true)));
    }
    // A format it can't make, and a driver that gives up halfway: a clear message, and nothing left open.
    F.with(|f| *f.borrow_mut() = Fake::default());
    let e = unsafe { nvidia::Nvidia::open(nv::create, 77 as _, &textures(2), Want { codec: Codec::Av1, ..want(0, Effort::Light) }) }.err().unwrap();
    assert_eq!((e.as_str(), f(|f| f.closed)), ("it can't make AV1", true));
    F.with(|f| *f.borrow_mut() = Fake { fail_at: 3, ..Default::default() });
    let mut c = unsafe { nvidia::Nvidia::open(nv::create, 77 as _, &textures(4), want(0, Effort::Light)) }.unwrap();
    assert!(c.send(0, 0, true, 6000).is_ok() && c.send(1, 1, false, 6000).is_ok());
    assert_eq!(c.send(2, 2, false, 6000).unwrap_err(), "nvEncEncodePicture gave 8 (made to fail)");
    drop(c);
    f(|f| assert!(f.closed));
}

// ── AMD ──

mod am {
    use super::*;
    use std::sync::atomic::AtomicI32;
    /// Everything alive, so a test can see that all of it was let go.
    pub static ALIVE: AtomicI32 = AtomicI32::new(0);
    #[derive(Default)]
    pub struct State {
        pub props: HashMap<String, i64>,
        pub b: bool,
        pub room: usize,
        pub inside: VecDeque<(i64, bool)>,
        pub out: VecDeque<(i64, Vec<u8>)>,
        pub n: i64,
        pub drained: bool,
        pub drop_at: i64,
        pub ended: bool,
        pub keys: usize,
        pub heads: bool,
    }
    thread_local!(pub static A: RefCell<State> = RefCell::default());
    pub fn a<R>(g: impl FnOnce(&mut State) -> R) -> R {
        A.with(|f| g(&mut f.borrow_mut()))
    }
    /// Laid out like every AMF object: the table of functions comes first.
    #[repr(C)]
    struct Obj<T> {
        table: *const T,
        pts: i64,
        key: bool,
        heads: bool,
        data: Vec<u8>,
        refs: i32,
    }
    fn name(p: *const u16) -> String {
        unsafe { String::from_utf16(std::slice::from_raw_parts(p, (0..).position(|i| *p.add(i) == 0).unwrap())).unwrap() }
    }
    fn value(v: &AMFVariantStruct) -> i64 {
        unsafe {
            match v.type_ {
                1 => v.__bindgen_anon_1.boolValue as i64,
                2 => v.__bindgen_anon_1.int64Value,
                5 => v.__bindgen_anon_1.sizeValue.width as i64,
                7 => (v.__bindgen_anon_1.rateValue.num / v.__bindgen_anon_1.rateValue.den) as i64,
                t => panic!("kind {t}"),
            }
        }
    }
    fn alive<T>(table: T, data: Vec<u8>, pts: i64) -> *mut Obj<T> {
        ALIVE.fetch_add(1, Relaxed);
        Box::into_raw(Box::new(Obj { table: Box::leak(Box::new(table)), pts, key: false, heads: false, data, refs: 1 }))
    }
    unsafe fn less<T>(o: *mut Obj<T>) -> i32 {
        unsafe {
            (*o).refs -= 1;
            let n = (*o).refs;
            assert!(n >= 0);
            if n == 0 {
                ALIVE.fetch_sub(1, Relaxed);
                drop(Box::from_raw(o));
            }
            n
        }
    }

    pub unsafe extern "C" fn init(version: u64, f: *mut *mut AMFFactory) -> AMF_RESULT {
        assert_eq!(version, amd::VERSION);
        unsafe {
            let mut t: AMFFactoryVtbl = zeroed();
            t.CreateContext = Some(context);
            t.CreateComponent = Some(component);
            *f = alive(t, vec![], 0) as _;
            ALIVE.fetch_sub(1, Relaxed); // the driver keeps this one
        }
        0
    }
    unsafe extern "C" fn context(_: *mut AMFFactory, c: *mut *mut AMFContext) -> AMF_RESULT {
        unsafe extern "C" fn dx(_: *mut AMFContext, d: *mut c_void, v: AMF_DX_VERSION) -> AMF_RESULT {
            assert_eq!((d as usize, v), (77, 110));
            0
        }
        unsafe extern "C" fn surface(_: *mut AMFContext, t: *mut c_void, s: *mut *mut AMFSurface, _: *mut AMFSurfaceObserver) -> AMF_RESULT {
            assert!((0x100..0x108).contains(&(t as usize)));
            unsafe {
                let mut v: AMFSurfaceVtbl = zeroed();
                v.SetPts = Some(pts);
                v.SetProperty = Some(sprop);
                v.Release = Some(srel);
                *s = alive(v, vec![], 0) as _;
            }
            0
        }
        unsafe extern "C" fn end(_: *mut AMFContext) -> AMF_RESULT { 0 }
        unsafe extern "C" fn rel(c: *mut AMFContext) -> i32 { unsafe { less(c as *mut Obj<AMFContextVtbl>) } }
        unsafe {
            let mut t: AMFContextVtbl = zeroed();
            t.InitDX11 = Some(dx); t.CreateSurfaceFromDX11Native = Some(surface); t.Terminate = Some(end); t.Release = Some(rel);
            *c = alive(t, vec![], 0) as _;
        }
        0
    }
    unsafe extern "C" fn pts(s: *mut AMFSurface, p: i64) {
        unsafe { (*(s as *mut Obj<AMFSurfaceVtbl>)).pts = p }
    }
    unsafe extern "C" fn sprop(s: *mut AMFSurface, n: *const u16, v: AMFVariantStruct) -> AMF_RESULT {
        let s = unsafe { &mut *(s as *mut Obj<AMFSurfaceVtbl>) };
        match name(n).as_str() {
            "ForcePictureType" => { assert_eq!((v.type_, value(&v)), (2, 2)); s.key = true }
            "InsertSPS" | "InsertPPS" => { assert_eq!((v.type_, value(&v)), (1, 1)); s.heads = true }
            n => panic!("{n}"),
        }
        0
    }
    unsafe extern "C" fn srel(s: *mut AMFSurface) -> i32 {
        unsafe { less(s as *mut Obj<AMFSurfaceVtbl>) }
    }
    unsafe extern "C" fn component(_: *mut AMFFactory, _: *mut AMFContext, id: *const u16, c: *mut *mut AMFComponent) -> AMF_RESULT {
        assert_eq!(name(id), "AMFVideoEncoderVCE_AVC");
        unsafe extern "C" fn set(_: *mut AMFComponent, n: *const u16, v: AMFVariantStruct) -> AMF_RESULT {
            let n = name(n);
            a(|a| {
                if n == "MaxConsecutiveBPictures" && !a.b || n == "HighMotionQualityBoostEnable" { return 11 }
                assert!(a.props.contains_key("Usage") || n == "Usage", "usage comes first, because it changes all the others");
                a.props.insert(n, value(&v));
                0
            })
        }
        unsafe extern "C" fn get(_: *mut AMFComponent, n: *const u16, v: *mut AMFVariantStruct) -> AMF_RESULT {
            assert_eq!(name(n), "ExtraData");
            let mut d = vec![0, 0, 0, 1];
            d.extend(SPS);
            d.extend([0, 0, 0, 1]);
            d.extend(PPS);
            unsafe { ((*v).type_, (*v).__bindgen_anon_1.pInterface) = (12, buffer(d, 0) as _) };
            0
        }
        unsafe extern "C" fn go(_: *mut AMFComponent, f: AMF_SURFACE_FORMAT, w: i32, h: i32) -> AMF_RESULT {
            assert_eq!((f, w, h), (1, 1920, 1080));
            0
        }
        unsafe extern "C" fn put(_: *mut AMFComponent, d: *mut AMFData) -> AMF_RESULT {
            let s = unsafe { &*(d as *mut Obj<AMFSurfaceVtbl>) };
            a(|a| {
                assert!(!a.drained);
                if a.inside.len() + a.out.len() >= a.room { return 25 }
                a.n += 1;
                let key = s.key || a.n % a.props["IDRPeriod"] == 1;
                a.keys += key as usize;
                a.heads |= s.heads;
                if a.drop_at == a.n { return 0 } // taken in, and never seen again
                a.inside.push_back((s.pts, key));
                let b = *a.props.get("BPicturesPattern").unwrap_or(&0) as usize;
                if key || a.inside.len() > b { flush(a) }
                0
            })
        }
        fn flush(a: &mut State) {
            let mut w: Vec<_> = a.inside.drain(..).collect();
            // A keyframe ends what came before it.
            if w.last().is_some_and(|l| l.1) && w.len() > 1 {
                let k = w.pop().unwrap();
                let l = w.pop().unwrap();
                w.insert(0, l);
                w.push(k);
            } else if let Some(l) = w.pop() {
                w.insert(0, l);
            }
            for (p, k) in w {
                a.out.push_back((p, picture(p as u64 / 10, k, 0, false)));
            }
        }
        unsafe extern "C" fn pull(_: *mut AMFComponent, d: *mut *mut AMFData) -> AMF_RESULT {
            match a(|a| (a.out.pop_front(), a.drained)) {
                (Some((p, b)), _) => unsafe { *d = buffer(b, p) as _; 0 },
                (None, true) => 23,
                (None, false) => 24,
            }
        }
        unsafe extern "C" fn drain(_: *mut AMFComponent) -> AMF_RESULT {
            a(|a| { flush(a); a.drained = true });
            0
        }
        unsafe extern "C" fn end(_: *mut AMFComponent) -> AMF_RESULT { a(|a| a.ended = true); 0 }
        unsafe extern "C" fn rel(c: *mut AMFComponent) -> i32 { unsafe { less(c as *mut Obj<AMFComponentVtbl>) } }
        unsafe {
            let mut t: AMFComponentVtbl = zeroed();
            t.SetProperty = Some(set); t.GetProperty = Some(get); t.Init = Some(go); t.SubmitInput = Some(put); t.QueryOutput = Some(pull);
            t.Drain = Some(drain); t.Terminate = Some(end); t.Release = Some(rel);
            *c = alive(t, vec![], 0) as _;
        }
        0
    }
    fn buffer(d: Vec<u8>, p: i64) -> *mut Obj<AMFBufferVtbl> {
        type B = Obj<AMFBufferVtbl>;
        unsafe extern "C" fn ask(b: *mut AMFBuffer, id: *const AMFGuid, o: *mut *mut c_void) -> AMF_RESULT {
            unsafe {
                assert_eq!(((*id).data1, (*id).data48), (0xb04b7248, 0xcb));
                (*(b as *mut B)).refs += 1;
                *o = b as _;
            }
            0
        }
        unsafe extern "C" fn time(b: *mut AMFBuffer) -> i64 { unsafe { (*(b as *mut B)).pts } }
        unsafe extern "C" fn size(b: *mut AMFBuffer) -> amf_size { unsafe { (&(*(b as *mut B)).data).len() as amf_size } }
        unsafe extern "C" fn native(b: *mut AMFBuffer) -> *mut c_void { unsafe { (&(*(b as *mut B)).data).as_ptr() as _ } }
        unsafe extern "C" fn rel(b: *mut AMFBuffer) -> i32 { unsafe { less(b as *mut B) } }
        let mut t: AMFBufferVtbl = unsafe { zeroed() };
        t.QueryInterface = Some(ask); t.GetPts = Some(time); t.GetSize = Some(size); t.GetNative = Some(native); t.Release = Some(rel);
        alive(t, d, p)
    }
}

#[test]
fn amd_makes_every_picture() {
    // With and without B-frames, on a card that can't make them, and on one with hardly any room.
    for (b, ask, room) in [(true, 0, 16), (true, 2, 16), (false, 2, 16), (true, 2, 4)] {
        am::A.with(|a| *a.borrow_mut() = am::State { b, room, ..Default::default() });
        let c = unsafe { amd::Amd::open(am::init, u64::MAX, 77 as _, &textures(SLOTS), want(ask, Effort::Balanced)) }.unwrap();
        assert_eq!(c.bframes(), if b { ask } else { 0 });
        let (out, free) = through(Box::new(c), 400, 133, 200);
        right(&out, 400);
        assert_eq!(free, SLOTS, "a texture was lost");
        assert_eq!(am::ALIVE.load(Relaxed), 0, "something wasn't let go");
        am::a(|a| {
            assert!(a.ended && a.drained && a.heads);
            assert_eq!((a.props["TargetBitrate"], a.props["VBVBufferSize"], a.props["RateControlMethod"], a.props["IDRPeriod"]), (3_000_000, 3_000_000, 1, 120));
        });
    }
    // A picture the encoder throws away costs that picture only.
    am::A.with(|a| *a.borrow_mut() = am::State { room: 16, drop_at: 50, ..Default::default() });
    let c = unsafe { amd::Amd::open(am::init, u64::MAX, 77 as _, &textures(SLOTS), want(0, Effort::Best)) }.unwrap();
    let (out, free) = through(Box::new(c), 200, 999, 999);
    assert_eq!((out.len(), free, am::ALIVE.load(Relaxed)), (199, SLOTS, 0));
}
