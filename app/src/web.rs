//! Web pages in scenes: overlay links, plus Orbyte's own alerts, chat box and Lottie player.
//!
//! Each page runs in WebView2 (Microsoft Edge) without a window. Windows draws it into a visual, and
//! the video thread captures that visual the way it captures a window, so transparency is kept.
use orbyte_core::Logger;
use orbyte_core::state::Page;
use orbyte_core::webdock;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant, SystemTime};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::*;
use windows::Graphics::Capture::GraphicsCaptureItem;
use windows::System::DispatcherQueueController;
use windows::UI::Composition::{Compositor, ContainerVisual};
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::System::WinRT::{CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT, DispatcherQueueOptions};
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, Interface, Result, w};
use windows_numerics::Vector2;

const OVERLAY: &str = include_str!("overlay.html");
const LOTTIE: &str = include_str!("../../ui/lottie_light.min.js");

/// How long a page is out of every scene before it sleeps.
const NAP: Duration = Duration::from_secs(60);

/// Pages ready to capture, by source id. The number changes when a page is reopened.
static ITEMS: LazyLock<Mutex<HashMap<String, (u64, GraphicsCaptureItem)>>> = LazyLock::new(Default::default);
/// Where to send messages from the video thread, and the pages it last asked for.
static DOOR: Mutex<Option<(Sender<Msg>, u32)>> = Mutex::new(None);
/// Which pages are in a scene on screen. The rest stay open but stop drawing.
pub fn show(ids: Vec<String>) {
    if let Some((tx, thread)) = &*DOOR.lock().unwrap() {
        let _ = tx.send(Msg::Show(ids));
        unsafe {
            let _ = PostThreadMessageW(*thread, WM_APP, WPARAM(0), LPARAM(0));
        }
    }
}
/// The last thing each plugin told its overlays, repeated to an overlay that opens later.
static LAST: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Default::default);
static SHOWN: Mutex<Option<Vec<String>>> = Mutex::new(None);
static PID: AtomicU32 = AtomicU32::new(0);
static MADE: AtomicU64 = AtomicU64::new(1);

pub fn item(id: &str) -> Option<(u64, GraphicsCaptureItem)> {
    ITEMS.lock().unwrap().get(id).cloned()
}
/// The browser process every page runs under, for capturing their sound.
pub fn pid() -> Option<u32> {
    Some(PID.load(Relaxed)).filter(|p| *p != 0)
}

pub enum Msg {
    /// The pages that should be open.
    Pages(Vec<Page>),
    /// Something for Orbyte's own pages: an alert or a chat line, as JSON.
    Post(String),
    /// From a plugin to its own overlays: plugin id, message as JSON.
    Plugin(String, String),
    Reload(String),
    Show(Vec<String>),
    Quit,
}

pub struct Web {
    tx: Sender<Msg>,
    thread: u32,
}
impl Web {
    pub fn start(log: Logger) -> Web {
        let (tx, rx) = channel();
        let (idt, idr) = channel();
        let l = log.clone();
        let made = std::thread::Builder::new().name("web".into()).spawn(move || {
            let _ = idt.send(unsafe { GetCurrentThreadId() });
            if let Err(e) = run(rx, log) {
                l(format!("Web pages: {e:?}"));
            }
            ITEMS.lock().unwrap().clear();
            PID.store(0, Relaxed);
        });
        let thread = made.ok().and_then(|_| idr.recv().ok()).unwrap_or(0);
        *DOOR.lock().unwrap() = Some((tx.clone(), thread));
        Web { tx, thread }
    }
    pub fn send(&self, m: Msg) {
        let _ = self.tx.send(m);
        unsafe {
            let _ = PostThreadMessageW(self.thread, WM_APP, WPARAM(0), LPARAM(0));
        }
    }
}

struct Open {
    ctl: ICoreWebView2Controller,
    view: ICoreWebView2,
    // Kept alive while the page is captured.
    _comp: ICoreWebView2CompositionController,
    _root: ContainerVisual,
}
struct Slot {
    /// When the page's own file last changed, for pages from this PC.
    edited: Option<SystemTime>,
    page: Page,
    no: u64,
    open: Option<Open>,
    /// Out of every scene since then.
    away: Option<Instant>,
    /// Its scripts are stopped too.
    asleep: bool,
    /// It has played sound, so it may be an alert that should be heard in any scene.
    loud: bool,
}
struct Pages {
    env: Option<ICoreWebView2Environment3>,
    asked: bool,
    slots: HashMap<String, Slot>,
    comp: Compositor,
    hwnd: HWND,
    log: Logger,
}
type All = Rc<RefCell<Pages>>;

fn run(rx: Receiver<Msg>, log: Logger) -> Result<()> {
    unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED);
        let o = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
        let _queue: DispatcherQueueController = CreateDispatcherQueueController(o)?;
        let comp = Compositor::new()?;
        let hwnd = CreateWindowExW(Default::default(), w!("STATIC"), w!("Orbyte pages"), WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None)?;
        let all: All = Rc::new(RefCell::new(Pages { env: None, asked: false, slots: HashMap::new(), comp, hwnd, log }));
        let (mut m, mut looked) = (MSG::default(), Instant::now());
        // The timer is a backstop in case a wake-up message is lost.
        SetTimer(None, 0, 500, None);
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
            while let Ok(x) = rx.try_recv() {
                match x {
                    Msg::Pages(p) => sync(&all, p),
                    Msg::Post(j) => {
                        for v in views(&all, |s| !matches!(s.page.kind.as_str(), "browser" | "plugin")) {
                            let _ = v.PostWebMessageAsJson(&HSTRING::from(&j));
                        }
                    }
                    Msg::Plugin(id, j) => {
                        LAST.lock().unwrap().insert(id.clone(), j.clone());
                        for v in views(&all, |s| s.page.kind == "plugin" && s.page.opt["plugin"] == id.as_str()) {
                            let _ = v.PostWebMessageAsJson(&HSTRING::from(&j));
                        }
                    }
                    Msg::Reload(id) => {
                        for v in views(&all, |s| s.page.id == id) {
                            stir(&all, &id);
                            wake(&v);
                            let _ = v.Reload();
                        }
                    }
                    Msg::Show(ids) => {
                        // Collected first: WebView2 may call back into us while it switches.
                        let mut list = vec![];
                        for (id, s) in all.borrow_mut().slots.iter_mut() {
                            let on = ids.contains(id);
                            s.away = if on { None } else { s.away.or(Some(Instant::now())) };
                            let woke = on && std::mem::take(&mut s.asleep);
                            list.extend(s.open.as_ref().map(|o| (o.ctl.clone(), woke.then(|| o.view.clone()), on)));
                        }
                        for (ctl, woke, on) in list {
                            let _ = ctl.SetIsVisible(on);
                            if let Some(v) = woke {
                                wake(&v);
                            }
                        }
                        *SHOWN.lock().unwrap() = Some(ids);
                    }
                    Msg::Quit => {
                        sync(&all, vec![]);
                        return Ok(());
                    }
                }
            }
            if looked.elapsed() > Duration::from_secs(2) {
                looked = Instant::now();
                reload_edited(&all);
                nap(&all);
            }
        }
    }
    Ok(())
}

/// The open pages that match. A copy, because WebView2 may call back into us (a page crashed, another one
/// finished opening) in the middle of any call, and that needs the list too.
fn views(all: &All, want: impl Fn(&Slot) -> bool) -> Vec<ICoreWebView2> {
    all.borrow().slots.values().filter(|s| want(s)).filter_map(|s| s.open.as_ref().map(|o| o.view.clone())).collect()
}

/// The file behind an overlay from this PC. Pasted code is kept as a file too.
pub fn file_of(p: &Page) -> Option<PathBuf> {
    let f = p.opt["file"].as_str().filter(|f| p.kind == "browser" && !f.is_empty())?;
    Some(f.strip_prefix("own:").map_or_else(|| PathBuf::from(f), crate::app::own_page))
}
/// Save the file and the overlay shows it, without touching Orbyte.
fn reload_edited(all: &All) {
    let mut list = vec![];
    for s in all.borrow_mut().slots.values_mut() {
        let Some(now) = file_of(&s.page).and_then(|f| webdock::edited(&f)) else { continue };
        if s.edited.replace(now) != Some(now) {
            s.asleep = false;
            s.away = s.away.map(|_| Instant::now());
            list.extend(s.open.as_ref().map(|o| o.view.clone()));
        }
    }
    for v in list {
        wake(&v);
        let _ = unsafe { v.Reload() };
    }
}

/// Lets a page run again. Showing a page wakes it too, but only once Windows gets to it.
fn wake(v: &ICoreWebView2) {
    unsafe {
        if let Ok(v) = v.cast::<ICoreWebView2_19>() {
            let _ = v.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL);
        }
        if let Ok(v) = v.cast::<ICoreWebView2_3>() {
            let _ = v.Resume();
        }
    }
}
/// Starts a page's wait again.
fn stir(all: &All, id: &str) {
    if let Some(s) = all.borrow_mut().slots.get_mut(id) {
        (s.asleep, s.away) = (false, s.away.map(|_| Instant::now()));
    }
}
/// Pages that have been out of every scene for a while stop completely: no scripts, no timers, less memory.
/// They carry on where they were when their scene comes back.
fn nap(all: &All) {
    // A copy, because asking a page something may call back into us.
    let list: Vec<_> = all.borrow().slots.iter().filter(|(_, s)| !s.asleep && !s.loud).filter_map(|(id, s)| s.open.as_ref().map(|o| (id.clone(), s.no, o.view.clone(), s.away.is_some_and(|t| t.elapsed() > NAP) && s.page.may_sleep()))).collect();
    for (id, no, v, now) in list {
        let mut on = false.into();
        if let Ok(v) = v.cast::<ICoreWebView2_8>() {
            let _ = unsafe { v.IsDocumentPlayingAudio(&mut on) };
        }
        let loud: bool = on.as_bool();
        if loud || now {
            let mut a = all.borrow_mut();
            let Some(s) = a.slots.get_mut(&id).filter(|s| s.no == no) else { continue };
            (s.loud, s.asleep) = (loud, !loud);
        }
        if loud || !now {
            continue;
        }
        unsafe {
            if let Ok(v) = v.cast::<ICoreWebView2_19>() {
                let _ = v.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW);
            }
            if let Ok(v) = v.cast::<ICoreWebView2_3>() {
                let _ = v.TrySuspend(&TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(()))));
            }
        }
    }
}

fn close(s: Slot) {
    ITEMS.lock().unwrap().remove(&s.page.id);
    if let Some(o) = s.open {
        unsafe {
            let _ = o.ctl.Close();
        }
    }
}

fn sync(all: &All, want: Vec<Page>) {
    let gone: Vec<Slot> = {
        let mut a = all.borrow_mut();
        let old: Vec<String> = a.slots.iter().filter(|(_, s)| !want.contains(&s.page)).map(|x| x.0.clone()).collect();
        old.iter().filter_map(|id| a.slots.remove(id)).collect()
    };
    gone.into_iter().for_each(close);
    let mut add = vec![];
    for p in want {
        let mut a = all.borrow_mut();
        if !a.slots.contains_key(&p.id) {
            let no = MADE.fetch_add(1, Relaxed);
            add.push((p.id.clone(), no));
            a.slots.insert(p.id.clone(), Slot { edited: file_of(&p).and_then(|f| webdock::edited(&f)), page: p, no, open: None, away: None, asleep: false, loud: false });
        }
    }
    if add.is_empty() {
        return;
    }
    if all.borrow().env.is_some() {
        for (id, no) in add {
            create(all, id, no);
        }
    } else if !std::mem::replace(&mut all.borrow_mut().asked, true) {
        if let Err(e) = environment(all) {
            all.borrow_mut().asked = false;
            (all.borrow().log)(format!("Web pages need WebView2: {e:?}"));
        }
    }
}

/// Separate from the interface's browser data, so a page can never see Orbyte's own.
fn environment(all: &All) -> Result<()> {
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Orbyte").join("pages");
    let opt = CoreWebView2EnvironmentOptions::default();
    unsafe {
        // Overlays from the same website share one process, which halves their memory.
        // Alerts must play sound without a click, and keep running while nobody looks at them.
        opt.set_additional_browser_arguments("--autoplay-policy=no-user-gesture-required --disable-background-timer-throttling --disable-renderer-backgrounding --process-per-site".into());
        let a = all.clone();
        let done = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(move |r, env| {
            let env = r.and_then(|_| env.ok_or_else(windows::core::Error::empty)).and_then(|e| e.cast::<ICoreWebView2Environment3>());
            match env {
                Ok(e) => {
                    a.borrow_mut().env = Some(e);
                    let ids: Vec<_> = a.borrow().slots.iter().map(|(k, s)| (k.clone(), s.no)).collect();
                    ids.into_iter().for_each(|(id, no)| create(&a, id, no));
                }
                Err(e) => {
                    a.borrow_mut().asked = false;
                    (a.borrow().log)(format!("Web pages need WebView2: {e:?}"));
                }
            }
            Ok(())
        }));
        CreateCoreWebView2EnvironmentWithOptions(None, &HSTRING::from(dir.as_os_str()), &ICoreWebView2EnvironmentOptions::from(opt), &done)
    }
}

fn create(all: &All, id: String, no: u64) {
    let (env, hwnd, log) = {
        let a = all.borrow();
        (a.env.clone(), a.hwnd, a.log.clone())
    };
    let Some(env) = env else { return };
    let a = all.clone();
    let done = CreateCoreWebView2CompositionControllerCompletedHandler::create(Box::new(move |r, c| {
        let got = r.and_then(|_| c.ok_or_else(windows::core::Error::empty));
        let page = a.borrow().slots.get(&id).filter(|s| s.no == no).map(|s| s.page.clone());
        // The source may have been changed or removed while its page was opening.
        let Some(page) = page else {
            if let Ok(c) = got {
                unsafe {
                    let _ = c.cast::<ICoreWebView2Controller>().and_then(|c| c.Close());
                }
            }
            return Ok(());
        };
        let comp = a.borrow().comp.clone();
        match got.and_then(|c| setup(&a, &comp, c, &page, no)) {
            Ok(o) => {
                let away = SHOWN.lock().unwrap().as_ref().is_some_and(|l| !l.contains(&id));
                if away {
                    let _ = unsafe { o.ctl.SetIsVisible(false) };
                }
                if let Some(s) = a.borrow_mut().slots.get_mut(&id) {
                    s.away = away.then(Instant::now);
                    s.open = Some(o);
                }
            }
            Err(e) => (a.borrow().log)(format!("Couldn't open a page: {e:?}")),
        }
        Ok(())
    }));
    if let Err(e) = unsafe { env.CreateCoreWebView2CompositionController(hwnd, &done) } {
        log(format!("Couldn't open a page: {e:?}"));
    }
}

/// Orbyte's own page for alerts, chat and Lottie, with its settings built in.
fn overlay(p: &Page) -> String {
    let mut opt = p.opt.clone();
    if p.kind == "lottie" {
        // The animation itself is a file, so it isn't sent around with every settings change.
        let d = std::fs::read(crate::app::lottie(p.opt["file"].as_str().unwrap_or(&p.id))).ok().and_then(|d| serde_json::from_slice::<serde_json::Value>(&d).ok());
        opt = serde_json::json!({ "data": d });
    }
    let cfg = serde_json::json!({ "kind": p.kind, "opt": opt }).to_string().replace('<', "\\u003c");
    let js = if p.kind == "lottie" { LOTTIE } else { "" };
    OVERLAY.replace("/*CONFIG*/", &format!("window.CFG={cfg};")).replace("/*LOTTIE*/", js)
}

/// A plugin's overlay. Its files come from its folder, it can only reach the websites it listed, and
/// it can't go to another page.
fn plugin_page(all: &All, view: &ICoreWebView2, p: &Page, token: &mut i64) -> Result<()> {
    let id = p.opt["plugin"].as_str().unwrap_or("").to_string();
    let page = p.opt["page"].as_str().unwrap_or("").to_string();
    let own = format!("{}/{id}/", orbyte_core::plugins::BASE);
    let env = all.borrow().env.clone().ok_or_else(windows::core::Error::empty)?;
    unsafe {
        view.AddWebResourceRequestedFilter(&HSTRING::from(format!("{}/*", orbyte_core::plugins::BASE)), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?;
        view.add_WebResourceRequested(
            &WebResourceRequestedEventHandler::create(Box::new(move |_, a| {
                let Some(a) = a else { return Ok(()) };
                let mut u = windows::core::PWSTR::null();
                a.Request()?.Uri(&mut u)?;
                let path = take_pwstr(u);
                let path = path.strip_prefix(orbyte_core::plugins::BASE).unwrap_or("").split(['?', '#']).next().unwrap_or("").to_string();
                let r = if path.starts_with(&format!("/{id}/")) || path.starts_with("/sdk.") { crate::app::plugin_file(&path) } else { None };
                let (code, body, head) = match r {
                    Some(r) => (200, r.body, format!("Content-Type: {}\r\nContent-Security-Policy: {}\r\nCache-Control: no-store\r\nAccess-Control-Allow-Origin: *", r.mime, r.policy)),
                    None => (404, vec![], String::new()),
                };
                let s = SHCreateMemStream(Some(&body));
                let r = env.CreateWebResourceResponse(s.as_ref(), code, windows::core::w!("OK"), &HSTRING::from(head))?;
                a.SetResponse(&r)
            })),
            token,
        )?;
        view.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, a| {
                let Some(a) = a else { return Ok(()) };
                let mut u = windows::core::PWSTR::null();
                a.Uri(&mut u)?;
                a.SetCancel(!take_pwstr(u).starts_with(&own))
            })),
            token,
        )?;
        let who = p.opt["plugin"].as_str().unwrap_or("").to_string();
        view.add_NavigationCompleted(
            &NavigationCompletedEventHandler::create(Box::new(move |v, _| {
                let j = LAST.lock().unwrap().get(&who).cloned();
                match (v, j) {
                    (Some(v), Some(j)) => v.PostWebMessageAsJson(&HSTRING::from(j)),
                    _ => Ok(()),
                }
            })),
            token,
        )?;
        view.Navigate(&HSTRING::from(format!("{}/{}/{page}", orbyte_core::plugins::BASE, p.opt["plugin"].as_str().unwrap_or(""))))
    }
}

/// An overlay from this PC. It gets an address of its own, so overlays can't read each other's saved
/// data, and only sees web files in its folder.
fn file_page(all: &All, view: &ICoreWebView2, p: &Page, file: PathBuf, token: &mut i64) -> Result<()> {
    let name: String = p.id.bytes().filter(|b| b.is_ascii_alphanumeric()).map(|b| b.to_ascii_lowercase() as char).collect();
    let home = format!("http://p{name}.page.localhost/");
    let env = all.borrow().env.clone().ok_or_else(windows::core::Error::empty)?;
    unsafe {
        view.AddWebResourceRequestedFilter(&HSTRING::from(format!("{home}*")), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?;
        let own = home.clone();
        view.add_WebResourceRequested(
            &WebResourceRequestedEventHandler::create(Box::new(move |_, a| {
                let Some(a) = a else { return Ok(()) };
                let (mut u, mut range) = (windows::core::PWSTR::null(), windows::core::PWSTR::null());
                let q = a.Request()?;
                q.Uri(&mut u)?;
                let range = q.Headers().and_then(|h| h.GetHeader(w!("Range"), &mut range)).map(|_| take_pwstr(range)).unwrap_or_default();
                let u = take_pwstr(u);
                let path = u.strip_prefix(&own).unwrap_or("").split(['?', '#']).next().unwrap_or("");
                let (code, body, head) = match webdock::overlay(&file, path, &range) {
                    Some(r) => {
                        let part = r.part.map(|(a, b, n)| format!("\r\nContent-Range: bytes {a}-{b}/{n}")).unwrap_or_default();
                        (if part.is_empty() { 200 } else { 206 }, r.body, format!("Content-Type: {}\r\nCache-Control: no-store\r\nAccept-Ranges: bytes{part}", r.mime))
                    }
                    None => (404, vec![], String::new()),
                };
                let s = SHCreateMemStream(Some(&body));
                let r = env.CreateWebResourceResponse(s.as_ref(), code, w!("OK"), &HSTRING::from(head))?;
                a.SetResponse(&r)
            })),
            token,
        )?;
        view.Navigate(&HSTRING::from(home))
    }
}

fn setup(all: &All, comp: &Compositor, c: ICoreWebView2CompositionController, p: &Page, no: u64) -> Result<Open> {
    unsafe {
        let ctl: ICoreWebView2Controller = c.cast()?;
        let view = ctl.CoreWebView2()?;
        let root = comp.CreateContainerVisual()?;
        root.SetSize(Vector2 { X: p.w as f32, Y: p.h as f32 })?;
        let inner = comp.CreateContainerVisual()?;
        inner.SetRelativeSizeAdjustment(Vector2 { X: 1.0, Y: 1.0 })?;
        root.Children()?.InsertAtTop(&inner)?;
        c.SetRootVisualTarget(&inner)?;
        ctl.cast::<ICoreWebView2Controller2>()?.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A: 0, R: 0, G: 0, B: 0 })?;
        if let Ok(c3) = ctl.cast::<ICoreWebView2Controller3>() {
            // One page pixel is one picture pixel, whatever the monitor's scaling.
            let _ = c3.SetShouldDetectMonitorScaleChanges(false);
            let _ = c3.SetRasterizationScale(1.0);
        }
        ctl.SetBounds(RECT { left: 0, top: 0, right: p.w as i32, bottom: p.h as i32 })?;
        ctl.SetIsVisible(true)?;
        let set = view.Settings()?;
        set.SetAreDefaultScriptDialogsEnabled(false)?;
        set.SetAreDefaultContextMenusEnabled(false)?;
        set.SetAreHostObjectsAllowed(false)?;
        set.SetIsWebMessageEnabled(p.kind != "browser")?;
        let mut token = 0;
        // A page can't open windows or use your camera, microphone or location.
        view.add_NewWindowRequested(&NewWindowRequestedEventHandler::create(Box::new(|_, a| a.map_or(Ok(()), |a| a.SetHandled(true)))), &mut token)?;
        view.add_PermissionRequested(&PermissionRequestedEventHandler::create(Box::new(|_, a| a.map_or(Ok(()), |a| a.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)))), &mut token)?;
        if let Ok(v4) = view.cast::<ICoreWebView2_4>() {
            v4.add_DownloadStarting(&DownloadStartingEventHandler::create(Box::new(|_, a| a.map_or(Ok(()), |a| a.SetCancel(true)))), &mut token)?;
        }
        // A crashed page comes back by itself.
        let (weak, id) = (Rc::downgrade(all), p.id.clone());
        view.add_ProcessFailed(
            &ProcessFailedEventHandler::create(Box::new(move |v, a| {
                let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED;
                if let Some(a) = a {
                    let _ = a.ProcessFailedKind(&mut kind);
                }
                if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED {
                    // Everything is gone, so start again from nothing.
                    let Some(all) = weak.upgrade() else { return Ok(()) };
                    if all.borrow().slots.get(&id).is_none_or(|s| s.no != no) {
                        return Ok(());
                    }
                    // Let go of the old pages only after the list is free again.
                    let old: Vec<Slot> = all.borrow_mut().slots.drain().map(|x| x.1).collect();
                    let want: Vec<Page> = old.iter().map(|s| s.page.clone()).collect();
                    drop(old);
                    ITEMS.lock().unwrap().clear();
                    PID.store(0, Relaxed);
                    {
                        let mut a = all.borrow_mut();
                        a.asked = false;
                        let env = a.env.take();
                        drop(a);
                        drop(env);
                    }
                    sync(&all, want);
                } else if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
                    && let Some(v) = v
                {
                    let _ = v.Reload();
                }
                Ok(())
            })),
            &mut token,
        )?;
        if p.kind == "plugin" {
            plugin_page(all, &view, p, &mut token)?;
        } else if p.kind == "browser" {
            if !p.css.trim().is_empty() {
                let css = serde_json::to_string(&p.css).unwrap_or_default();
                let js = format!("addEventListener('DOMContentLoaded',()=>{{const s=document.createElement('style');s.textContent={css};document.head.append(s)}})");
                let done = AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(|_, _| Ok(())));
                view.AddScriptToExecuteOnDocumentCreated(&HSTRING::from(js), &done)?;
            }
            match file_of(p) {
                Some(f) => file_page(all, &view, p, f, &mut token)?,
                None => view.Navigate(&HSTRING::from(&p.url))?,
            }
        } else {
            view.NavigateToString(&HSTRING::from(overlay(p)))?;
        }
        let mut pid = 0;
        view.BrowserProcessId(&mut pid)?;
        PID.store(pid, Relaxed);
        ITEMS.lock().unwrap().insert(p.id.clone(), (no, GraphicsCaptureItem::CreateFromVisual(&root)?));
        Ok(Open { ctl, view, _comp: c, _root: root })
    }
}
