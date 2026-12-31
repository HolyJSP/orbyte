//! Screens, windows and cameras.
use crate::gpu::{Gpu, Pic};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Graphics::Capture::*;
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Graphics::SizeInt32;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoTaskMemFree};
use windows::Win32::System::Threading::*;
use windows::Win32::System::WinRT::Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, Interface, PWSTR, Result, factory};

#[derive(Serialize, Clone, Debug)]
pub struct Choice {
    pub id: String,
    pub name: String,
    pub note: String,
}

pub fn wide(b: &[u16]) -> String {
    String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())])
}

fn monitor_list() -> Vec<(HMONITOR, MONITORINFOEXW)> {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, p: LPARAM) -> BOOL {
        let v = unsafe { &mut *(p.0 as *mut Vec<(HMONITOR, MONITORINFOEXW)>) };
        let mut i = MONITORINFOEXW::default();
        i.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        if unsafe { GetMonitorInfoW(m, &mut i.monitorInfo) }.as_bool() {
            v.push((m, i));
        }
        true.into()
    }
    let mut v = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&mut v as *mut _ as isize));
    }
    v
}

pub fn monitors() -> Vec<Choice> {
    let mut n = 0;
    monitor_list()
        .into_iter()
        .map(|(_, i)| {
            n += 1;
            let r = i.monitorInfo.rcMonitor;
            let main = i.monitorInfo.dwFlags & 1 != 0;
            Choice { id: format!("mon:{}", wide(&i.szDevice)), name: format!("Screen {n}{}", if main { " (main)" } else { "" }), note: format!("{} × {}", r.right - r.left, r.bottom - r.top) }
        })
        .collect()
}

pub fn exe_of(pid: u32) -> String {
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return String::new() };
        let mut b = [0u16; 1024];
        let mut n = 1024;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).is_ok();
        let _ = CloseHandle(h);
        if ok { wide(&b).rsplit('\\').next().unwrap_or("").to_string() } else { String::new() }
    }
}

struct Win {
    hwnd: HWND,
    title: String,
    exe: String,
    class: String,
}

fn describe(hwnd: HWND) -> Win {
    unsafe {
        let (mut t, mut c, mut pid) = ([0u16; 256], [0u16; 128], 0);
        GetWindowTextW(hwnd, &mut t);
        GetClassNameW(hwnd, &mut c);
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        Win { hwnd, title: wide(&t), class: wide(&c), exe: exe_of(pid) }
    }
}

fn window_list() -> Vec<Win> {
    unsafe extern "system" fn each(h: HWND, p: LPARAM) -> BOOL {
        let v = unsafe { &mut *(p.0 as *mut Vec<HWND>) };
        unsafe {
            let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
            let mut cloaked = 0u32;
            let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut _ as _, 4);
            if IsWindowVisible(h).as_bool() && cloaked == 0 && ex & WS_EX_TOOLWINDOW.0 == 0 && GetWindowTextLengthW(h) > 0 {
                v.push(h);
            }
        }
        true.into()
    }
    let mut v: Vec<HWND> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut v as *mut _ as isize));
    }
    let me = std::process::id();
    v.into_iter()
        .filter(|h| {
            let mut pid = 0;
            unsafe { GetWindowThreadProcessId(*h, Some(&mut pid)) };
            pid != me
        })
        .map(describe)
        .filter(|w| !w.exe.is_empty() && w.class != "Progman")
        .collect()
}

pub fn windows() -> Vec<Choice> {
    window_list().into_iter().map(|w| Choice { id: format!("win:{}|{}|{}", w.exe, w.class, w.title), name: w.title, note: w.exe }).collect()
}

/// What someone can see of a window: without the invisible border Windows keeps around it for resizing.
fn seen(h: HWND) -> Option<[i32; 4]> {
    let mut r = RECT::default();
    unsafe { DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as _, std::mem::size_of::<RECT>() as u32) }.ok()?;
    Some([r.left, r.top, r.right, r.bottom])
}

pub fn minimized(me: HWND) -> bool {
    unsafe { IsIconic(me).as_bool() }
}

/// Is our window minimized, or completely behind the window you're using?
pub fn covered(me: HWND) -> bool {
    if minimized(me) {
        return true;
    }
    // Kept on top of everything, so nothing can hide it.
    if unsafe { GetWindowLongPtrW(me, GWL_EXSTYLE) } as u32 & WS_EX_TOPMOST.0 != 0 {
        return false;
    }
    unsafe {
        let f = GetForegroundWindow();
        if f.0.is_null() || f == me || !IsWindowVisible(f).as_bool() || IsIconic(f).as_bool() || GetWindowLongPtrW(f, GWL_EXSTYLE) as u32 & (WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0) != 0 {
            return false;
        }
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(f, DWMWA_CLOAKED, &mut cloaked as *mut _ as _, 4);
        let w = describe(f);
        if cloaked != 0 || !orbyte_core::cover::hides(&w.exe, &w.class) {
            return false;
        }
        matches!((seen(me), seen(f)), (Some(a), Some(b)) if orbyte_core::cover::inside(a, b))
    }
}

/// Program and title of whatever is in front.
pub fn foreground() -> Option<(String, String)> {
    let h = unsafe { GetForegroundWindow() };
    if h.0.is_null() {
        return None;
    }
    let w = describe(h);
    Some((w.exe, w.title))
}

/// What `veil` needs to know about the keys and the pointer: Shift+Tab, Esc, and whether the pointer can be seen.
pub fn keys() -> (bool, bool, bool) {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL, VK_ESCAPE, VK_MENU, VK_SHIFT, VK_TAB};
    unsafe {
        let down = |k: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY| GetAsyncKeyState(k.0 as i32) < 0;
        let mut c = CURSORINFO { cbSize: std::mem::size_of::<CURSORINFO>() as u32, ..Default::default() };
        let pointer = GetCursorInfo(&mut c).is_err() || c.flags.0 & CURSOR_SHOWING.0 != 0;
        (down(VK_TAB) && down(VK_SHIFT) && !down(VK_CONTROL) && !down(VK_MENU), down(VK_ESCAPE), pointer)
    }
}
/// The program you're using, if it's what one of these captures: that window, or anything that fills the whole
/// screen, as games do and ordinary maximized windows don't.
pub fn playing<'a>(mut targets: impl Iterator<Item = &'a str>) -> Option<String> {
    let h = unsafe { GetForegroundWindow() };
    if h.0.is_null() {
        return None;
    }
    let exe = describe(h).exe;
    let full = || unsafe {
        let mut i = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let ok = GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut i).as_bool();
        let r = i.rcMonitor;
        ok && seen(h).is_some_and(|s| orbyte_core::cover::inside([r.left, r.top, r.right, r.bottom], s))
    };
    let hit = targets.any(|t| match t.strip_prefix("win:") {
        Some(t) => t.split('|').next().is_some_and(|e| e.eq_ignore_ascii_case(&exe)),
        None => full(),
    });
    (hit && !exe.is_empty()).then_some(exe)
}
pub fn running(exe: &str) -> bool {
    window_list().iter().any(|w| w.exe.eq_ignore_ascii_case(exe))
}

/// Finds a saved window again, even after the program was restarted or its title changed.
fn find_window(id: &str) -> Option<HWND> {
    let mut p = id.splitn(3, '|');
    let (exe, class, title) = (p.next()?, p.next()?, p.next()?);
    let score = |w: &Win| (w.exe.eq_ignore_ascii_case(exe)) as u8 * 4 + (w.title == title) as u8 * 2 + (w.class == class) as u8;
    window_list().into_iter().filter(|w| w.exe.eq_ignore_ascii_case(exe)).max_by_key(score).map(|w| w.hwnd)
}

pub fn winrt_device(g: &Gpu) -> Result<IDirect3DDevice> {
    unsafe { CreateDirect3D11DeviceFromDXGIDevice(&g.dev.cast::<IDXGIDevice>()?)?.cast() }
}

/// The fastest output's frame rate.
/// Safe drawing: copy every picture first.
pub static COPY: AtomicBool = AtomicBool::new(false);
pub static FPS: AtomicU32 = AtomicU32::new(60);

struct Grab {
    pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    size: SizeInt32,
    /// The most pictures a second it was last asked for.
    fps: u32,
    closed: Arc<AtomicBool>,
    /// The newest picture. Windows hands them over in order and drops new ones when nobody takes
    /// the old, so they're taken as they arrive.
    fresh: Arc<Mutex<Option<Direct3D11CaptureFrame>>>,
    /// The one being drawn from. Windows doesn't touch it until it's handed back.
    held: Option<Direct3D11CaptureFrame>,
    _item: GraphicsCaptureItem,
}

/// Twice as often as they're used. A game's pictures come unevenly, and asking for exactly 60 a second can
/// give fewer than 60.
fn pace(s: &GraphicsCaptureSession, fps: u32) {
    let _ = s.SetMinUpdateInterval(windows::Foundation::TimeSpan { Duration: 10_000_000 / fps.max(5) as i64 / 2 });
}

/// A screen or window being captured.
pub struct ScreenCapture {
    id: String,
    grab: Option<Grab>,
    tex: Option<(ID3D11Texture2D, Pic)>,
    /// `tex` is ours, not one of Windows' pictures.
    copied: bool,
    retry: Instant,
    /// Which version of a web page this is showing.
    made: u64,
    used: Instant,
    pub error: Option<String>,
}

impl ScreenCapture {
    pub fn new(id: &str) -> Self {
        ScreenCapture { id: id.into(), grab: None, tex: None, copied: false, retry: Instant::now(), made: 0, used: Instant::now(), error: None }
    }

    fn open(&self, dev: &IDirect3DDevice) -> Result<Grab> {
        unsafe {
            let interop = factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
            let gone = || windows::core::Error::new(E_FAIL, "It isn't open right now");
            let item: GraphicsCaptureItem = if let Some(page) = self.id.strip_prefix("web:") {
                crate::web::item(page).ok_or_else(|| windows::core::Error::new(E_FAIL, "The page is still opening"))?.1
            } else if let Some(dev) = self.id.strip_prefix("mon:") {
                let all = monitor_list();
                let m = all.iter().find(|(_, i)| wide(&i.szDevice) == dev).or(all.first()).ok_or_else(gone)?;
                interop.CreateForMonitor(m.0)?
            } else {
                interop.CreateForWindow(find_window(self.id.trim_start_matches("win:")).ok_or_else(gone)?)?
            };
            let size = item.Size()?;
            let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(dev, DirectXPixelFormat::B8G8R8A8UIntNormalized, 3, size)?;
            let fresh: Arc<Mutex<Option<Direct3D11CaptureFrame>>> = Default::default();
            let f = fresh.clone();
            pool.FrameArrived(&windows::Foundation::TypedEventHandler::new(move |p: windows::core::Ref<Direct3D11CaptureFramePool>, _| {
                let mut last = f.lock().unwrap();
                while let Ok(n) = p.ok()?.TryGetNextFrame() {
                    if let Some(old) = last.replace(n) {
                        let _ = old.Close();
                    }
                }
                drop(last);
                crate::bell::picture();
                Ok(())
            }))?;
            let session = pool.CreateCaptureSession(&item)?;
            // Newer Windows only: no yellow border, and no more pictures than we can use. A game at
            // 300 fps would otherwise have every single frame copied.
            let _ = session.SetIsBorderRequired(false);
            let fps = FPS.load(Relaxed);
            pace(&session, fps);
            let closed = Arc::new(AtomicBool::new(false));
            let c = closed.clone();
            item.Closed(&windows::Foundation::TypedEventHandler::new(move |_, _| {
                c.store(true, Relaxed);
                Ok(())
            }))?;
            session.StartCapture()?;
            Ok(Grab { pool, session, size, fps, closed, fresh, held: None, _item: item })
        }
    }

    /// The newest picture. Reconnects by itself when a window closes and comes back.
    pub fn poll(&mut self, g: &Gpu, dev: &IDirect3DDevice) -> Option<Pic> {
        self.used = Instant::now();
        let page = self.id.strip_prefix("web:").and_then(crate::web::item).map_or(0, |i| i.0);
        if self.grab.as_ref().is_some_and(|x| x.closed.load(Relaxed)) || page != self.made {
            self.made = page;
            self.close();
            self.tex = None;
        }
        if self.grab.is_none() && Instant::now() >= self.retry {
            self.retry = Instant::now() + Duration::from_secs(1);
            match self.open(dev) {
                Ok(x) => (self.grab, self.error) = (Some(x), None),
                // Not there anymore, so its last picture goes too.
                Err(e) => (self.error, self.tex) = (Some(e.message()), None),
            }
        }
        if self.grab.is_some() {
            if let Err(e) = self.update(g, dev) {
                self.error = Some(e.message());
                self.close();
            }
        }
        self.tex.as_ref().map(|t| t.1.clone())
    }

    fn update(&mut self, g: &Gpu, dev: &IDirect3DDevice) -> Result<()> {
        let x = self.grab.as_mut().unwrap();
        let fps = FPS.load(Relaxed);
        if x.fps != fps {
            x.fps = fps;
            pace(&x.session, fps);
        }
        let Some(f) = x.fresh.lock().unwrap().take() else { return Ok(()) };
        let size = f.ContentSize()?;
        let a: IDirect3DDxgiInterfaceAccess = f.Surface()?.cast()?;
        let src: ID3D11Texture2D = unsafe { a.GetInterface()? };
        // Right after a resize, a picture can still be in a buffer of the old size while it already reports the
        // new one. Go by the buffer: copying past its end can take the graphics driver down.
        let mut real = D3D11_TEXTURE2D_DESC::default();
        unsafe { src.GetDesc(&mut real) };
        let (w, h) = orbyte_core::cover::part((size.Width, size.Height), (real.Width, real.Height));
        let web = self.id.starts_with("web:");
        let direct = !COPY.load(Relaxed) && (w, h) == (real.Width, real.Height) && real.BindFlags & D3D11_BIND_SHADER_RESOURCE.0 as u32 != 0;
        let made = if direct { g.pic(&src, w, h, !web).ok() } else { None };
        let mut keep = None;
        if let Some(mut p) = made {
            // Draw straight from Windows' picture. A copy would move the whole screen again for nothing.
            p.premul = web;
            self.tex = Some((src, p));
            self.copied = false;
            keep = Some(f.clone());
        } else {
            if !self.copied || self.tex.as_ref().is_none_or(|t| (t.1.w, t.1.h) != (w, h)) {
                let t = g.texture(w, h, D3D11_BIND_SHADER_RESOURCE.0 as u32, None)?;
                let mut p = g.pic(&t, w, h, !web)?;
                p.premul = web;
                self.tex = Some((t, p));
                self.copied = true;
            }
            let part = D3D11_BOX { left: 0, top: 0, front: 0, right: w, bottom: h, back: 1 };
            unsafe { g.ctx.CopySubresourceRegion(&self.tex.as_ref().unwrap().0, 0, 0, 0, 0, &src, 0, Some(&part)) };
        }
        g.changed();
        if !self.id.starts_with("web:") {
            crate::bell::TAKEN.store(f.SystemRelativeTime().map_or(0, |t| t.Duration), Relaxed);
        }
        let direct = keep.is_some();
        if let Some(old) = std::mem::replace(&mut x.held, keep) {
            let _ = old.Close();
        }
        if !direct {
            f.Close()?;
        }
        if size != x.size && size.Width > 0 && size.Height > 0 {
            x.size = size;
            // One that arrived meanwhile is from before the change. Its buffer goes away now.
            let old = x.fresh.lock().unwrap().take();
            if let Some(old) = old {
                let _ = old.Close();
            }
            x.pool.Recreate(dev, DirectXPixelFormat::B8G8R8A8UIntNormalized, 3, size)?;
        }
        Ok(())
    }

    /// Nobody can see it right now: stop copying pictures until someone can. The last picture stays, so
    /// a scene that comes back never starts black.
    pub fn rest(&mut self) {
        if self.grab.is_some() && self.used.elapsed() > Duration::from_secs(5) {
            self.close();
            self.retry = Instant::now();
        }
    }

    fn close(&mut self) {
        if let Some(x) = self.grab.take() {
            let _ = x.session.Close();
            let _ = x.pool.Close();
            if let Some(f) = x.held {
                let _ = f.Close();
            }
            if let Some(f) = x.fresh.lock().unwrap().take() {
                let _ = f.Close();
            }
        }
    }
}
impl Drop for ScreenCapture {
    fn drop(&mut self) {
        self.close();
    }
}

// ── Cameras ──

fn camera_list() -> Vec<(String, String, IMFActivate)> {
    unsafe {
        let mut a = None;
        if MFCreateAttributes(&mut a, 1).is_err() {
            return vec![];
        }
        let a = a.unwrap();
        let _ = a.SetGUID(&MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE, &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID);
        let (mut list, mut n) = (std::ptr::null_mut(), 0);
        if MFEnumDeviceSources(&a, &mut list, &mut n).is_err() || list.is_null() {
            return vec![];
        }
        let text = |x: &IMFActivate, k| {
            let mut b = [0u16; 512];
            let _ = x.GetString(k, &mut b, None);
            wide(&b)
        };
        let v = (0..n as usize)
            .filter_map(|i| std::ptr::read(list.add(i)))
            .map(|x| (text(&x, &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK), text(&x, &MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME), x))
            .collect();
        CoTaskMemFree(Some(list as _));
        v
    }
}
pub fn cameras() -> Vec<Choice> {
    camera_list().into_iter().map(|(id, name, _)| Choice { id: format!("cam:{id}"), name, note: "Camera".into() }).collect()
}

/// One picture from a camera or clip: already on the graphics card, or in memory.
pub struct Shot {
    w: u32,
    h: u32,
    bgra: Vec<u8>,
    /// The picture and its place in it. The sample is held so the picture isn't reused too early.
    card: Option<(ID3D11Texture2D, u32, IMFSample)>,
}
unsafe impl Send for Shot {} // Direct3D and Media Foundation objects here are free-threaded
impl Shot {
    pub fn new(s: IMFSample, w: u32, h: u32, stride: i32) -> Result<Option<Shot>> {
        unsafe {
            if let Ok(b) = s.GetBufferByIndex(0).and_then(|b| b.cast::<IMFDXGIBuffer>()) {
                let mut p: *mut std::ffi::c_void = std::ptr::null_mut();
                b.GetResource(&ID3D11Texture2D::IID, &mut p)?;
                let t = ID3D11Texture2D::from_raw(p);
                return Ok(Some(Shot { w, h, bgra: vec![], card: Some((t, b.GetSubresourceIndex()?, s)) }));
            }
        }
        Shot::copy(&s, w, h, stride)
    }
    fn copy(s: &IMFSample, w: u32, h: u32, stride: i32) -> Result<Option<Shot>> {
        unsafe {
            let b = s.ConvertToContiguousBuffer()?;
            let (mut p, mut n) = (std::ptr::null_mut(), 0);
            b.Lock(&mut p, None, Some(&mut n))?;
            let row = stride.unsigned_abs() as usize;
            let mut shot = None;
            if n as usize >= row * h as usize && row >= w as usize * 4 {
                let mut bgra = Vec::with_capacity((w * h * 4) as usize);
                for y in 0..h as usize {
                    let y = if stride < 0 { h as usize - 1 - y } else { y };
                    bgra.extend_from_slice(std::slice::from_raw_parts(p.add(y * row), w as usize * 4));
                }
                shot = Some(Shot { w, h, bgra, card: None });
            }
            b.Unlock()?;
            Ok(shot)
        }
    }
}
/// Upload a new picture if there is one, and return the newest.
pub fn show(shot: &Mutex<Option<Shot>>, tex: &mut Option<(ID3D11Texture2D, Pic)>, g: &Gpu) -> Option<Pic> {
    if let Some(s) = shot.lock().unwrap().take() {
        if tex.as_ref().is_none_or(|t| (t.1.w, t.1.h) != (s.w, s.h)) {
            *tex = g.texture(s.w, s.h, D3D11_BIND_SHADER_RESOURCE.0 as u32, None).and_then(|t| g.pic(&t, s.w, s.h, true).map(|p| (t, p))).ok();
        }
        if let Some((t, _)) = tex {
            unsafe {
                if let Some((from, at, _)) = &s.card {
                    let mut real = D3D11_TEXTURE2D_DESC::default();
                    from.GetDesc(&mut real);
                    let (w, h) = orbyte_core::cover::part((s.w as i32, s.h as i32), (real.Width, real.Height));
                    let part = D3D11_BOX { left: 0, top: 0, front: 0, right: w, bottom: h, back: 1 };
                    g.ctx.CopySubresourceRegion(&*t, 0, 0, 0, 0, from, *at, Some(&part));
                } else {
                    g.ctx.UpdateSubresource(&*t, 0, None, s.bgra.as_ptr() as _, s.w * 4, 0);
                }
            }
            g.changed();
        }
    }
    tex.as_ref().map(|t| t.1.clone())
}

pub struct Camera {
    shot: Arc<Mutex<Option<Shot>>>,
    stop: Arc<AtomicBool>,
    pub error: Arc<Mutex<Option<String>>>,
    tex: Option<(ID3D11Texture2D, Pic)>,
    /// Shown this much later, to match a slower sound. Pictures wait here, oldest first, and `spare` is used again.
    late: Duration,
    line: std::collections::VecDeque<(Instant, ID3D11Texture2D, Pic)>,
    spare: Vec<(ID3D11Texture2D, Pic)>,
    /// The most pixels high it's shown anywhere, and how many pictures a second are used.
    need: Arc<[AtomicU32; 2]>,
}

impl Camera {
    pub fn new(id: &str, g: &Gpu, need: (u32, u32)) -> Camera {
        let mut mgr = Mgr(g.mgr.clone());
        let c = Camera { shot: Default::default(), stop: Default::default(), error: Default::default(), tex: None, late: Duration::ZERO, line: Default::default(), spare: vec![], need: Arc::new([AtomicU32::new(need.0), AtomicU32::new(need.1)]) };
        let (id, shot, stop, error, need) = (id.trim_start_matches("cam:").to_string(), c.shot.clone(), c.stop.clone(), c.error.clone(), c.need.clone());
        std::thread::spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            }
            while !stop.load(Relaxed) {
                let _ = &mgr;
                if let Err(e) = read_camera(&id, mgr.0.as_ref(), &shot, &stop, &error, &need) {
                    mgr.0 = None; // next time without the graphics card's help
                    *error.lock().unwrap() = Some(e.message());
                }
                std::thread::sleep(Duration::from_millis(if stop.load(Relaxed) { 0 } else { 1500 }));
            }
        });
        c
    }
    /// It may be shown bigger or smaller now.
    pub fn need(&self, h: u32, fps: u32) {
        self.need[0].store(h, Relaxed);
        self.need[1].store(fps, Relaxed);
    }
    pub fn delay(&mut self, ms: u64) {
        self.late = Duration::from_millis(ms.min(500));
    }
    pub fn poll(&mut self, g: &Gpu) -> Option<Pic> {
        if self.late.is_zero() {
            (self.line, self.spare) = Default::default(); // gives the memory back
            return show(&self.shot, &mut self.tex, g);
        }
        let mut new = None;
        if self.shot.lock().unwrap().is_some() {
            new = self.spare.pop();
            show(&self.shot, &mut new, g);
        }
        if let Some((t, p)) = new {
            self.line.push_back((Instant::now(), t, p));
        }
        while self.line.front().is_some_and(|f| f.0.elapsed() >= self.late) {
            let (_, t, p) = self.line.pop_front().unwrap();
            let old = self.tex.replace((t, p));
            self.spare.extend(old.filter(|o| self.spare.len() < 2 && self.tex.as_ref().is_some_and(|n| (n.1.w, n.1.h) == (o.1.w, o.1.h))));
            g.changed();
        }
        self.tex.as_ref().map(|t| t.1.clone())
    }
}
impl Drop for Camera {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
    }
}

/// Start a reader that hands over finished pictures, on the graphics card when `mgr` is given.
pub fn reader_settings(mgr: Option<&IMFDXGIDeviceManager>) -> Result<IMFAttributes> {
    unsafe {
        let mut a = None;
        MFCreateAttributes(&mut a, 3)?;
        let a = a.unwrap();
        a.SetUINT32(&MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, 1)?;
        if let Some(m) = mgr {
            a.SetUnknown(&MF_SOURCE_READER_D3D_MANAGER, m)?;
        }
        Ok(a)
    }
}
pub fn picture_type(card: bool) -> Result<IMFMediaType> {
    unsafe {
        let t = MFCreateMediaType()?;
        t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        t.SetGUID(&MF_MT_SUBTYPE, if card { &MFVideoFormat_ARGB32 } else { &MFVideoFormat_RGB32 })?;
        Ok(t)
    }
}
/// The device manager is free-threaded; the type just doesn't say so.
pub struct Mgr(pub Option<IMFDXGIDeviceManager>);
unsafe impl Send for Mgr {}

fn read_camera(id: &str, mgr: Option<&IMFDXGIDeviceManager>, shot: &Mutex<Option<Shot>>, stop: &AtomicBool, error: &Mutex<Option<String>>, need: &[AtomicU32; 2]) -> Result<()> {
    unsafe {
        let cam = camera_list().into_iter().find(|c| c.0 == id).ok_or_else(|| windows::core::Error::new(E_FAIL, "That camera isn't plugged in"))?;
        let src: IMFMediaSource = cam.2.ActivateObject()?;
        let set = reader_settings(mgr)?;
        set.SetUINT32(&MF_LOW_LATENCY, 1)?; // don't save up pictures before handing them over
        let r = MFCreateSourceReaderFromMediaSource(&src, &set)?;
        let video = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
        // Big enough for how it's shown, and no bigger. A small camera box doesn't need 1080p.
        let (mut types, mut modes) = (vec![], vec![]);
        for i in 0.. {
            let Ok(t) = r.GetNativeMediaType(video, i) else { break };
            let (s, f) = (t.GetUINT64(&MF_MT_FRAME_SIZE).unwrap_or(0), t.GetUINT64(&MF_MT_FRAME_RATE).unwrap_or(1));
            let kind = t.GetGUID(&MF_MT_SUBTYPE).unwrap_or_default();
            let quick = if kind == MFVideoFormat_NV12 || kind == MFVideoFormat_YUY2 { 2 } else if kind == MFVideoFormat_MJPG { 1 } else { 0 };
            modes.push(orbyte_core::lean::Mode { w: (s >> 32) as u32, h: s as u32, fps: ((f >> 32) as f64 / (f & 0xffff_ffff).max(1) as f64).round() as u32, quick });
            types.push(t);
        }
        let pick = || orbyte_core::lean::camera(&modes, need[0].load(Relaxed), need[1].load(Relaxed));
        let mine = pick();
        if let Some(i) = mine {
            let _ = r.SetCurrentMediaType(video, None, &types[i]);
        }
        let (mut looked, mut small) = (Instant::now(), 0);
        r.SetCurrentMediaType(video, None, &picture_type(mgr.is_some())?)?;
        let size = || -> Result<(u32, u32, i32)> {
            let t = r.GetCurrentMediaType(video)?;
            let s = t.GetUINT64(&MF_MT_FRAME_SIZE)?;
            let w = (s >> 32) as u32;
            Ok((w, s as u32, t.GetUINT32(&MF_MT_DEFAULT_STRIDE).map(|v| v as i32).unwrap_or(w as i32 * 4)))
        };
        let (mut w, mut h, mut stride) = size()?;
        while !stop.load(Relaxed) {
            let (mut flags, mut s) = (0, None);
            r.ReadSample(video, 0, None, Some(&mut flags), None, Some(&mut s))?;
            if flags & MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED.0 as u32 != 0 {
                (w, h, stride) = size()?;
            }
            if flags & (MF_SOURCE_READERF_ERROR.0 | MF_SOURCE_READERF_ENDOFSTREAM.0) as u32 != 0 {
                return Err(windows::core::Error::new(E_FAIL, "The camera stopped"));
            }
            // Made bigger, and it stayed that way: start it again with a sharper picture. Smaller waits for next time.
            if looked.elapsed() > Duration::from_secs(1) {
                looked = Instant::now();
                let more = pick().zip(mine).is_some_and(|(a, b)| modes[a].h > modes[b].h);
                small = if more { small + 1 } else { 0 };
                if small >= 2 {
                    break;
                }
            }
            let Some(s) = s else { continue };
            if let Some(x) = Shot::new(s, w, h, stride)? {
                *shot.lock().unwrap() = Some(x);
                crate::bell::picture();
                *error.lock().unwrap() = None;
            }
        }
        let _ = src.Shutdown();
        Ok(())
    }
}
