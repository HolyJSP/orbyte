//! The window, the interface inside it, and the messages between the interface and the engine.
use crate::accounts::{self, Accounts};
use crate::studio::{Studio, VideoMsg};
use crate::web::{Msg, Web};
use crate::{audio, capture};
use base64::Engine as _;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState, hotkey::HotKey};
use include_dir::{Dir, include_dir};
use orbyte_core::games::{self, Game};
use orbyte_core::profiles::Profiles;
use orbyte_core::adapt::Adapt;
use orbyte_core::feeds::{self, Out};
use orbyte_core::marks::{Marks, Spot};
use orbyte_core::remote::{self, Remote};
use orbyte_core::twitch::{self, Twitch};
use orbyte_core::sites::{self, Kick, Login, YouTube};
use orbyte_core::{obs, plugins, speed, update};
use serde_json::{Value, json};
use std::borrow::Cow;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, FILETIME, GetLastError, HANDLE, SYSTEMTIME};
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::Recovery::{REGISTER_APPLICATION_RESTART_FLAGS, RegisterApplicationRestart};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
use windows::Win32::System::Threading::{ABOVE_NORMAL_PRIORITY_CLASS, CreateMutexW, GetCurrentProcess, GetProcessTimes, GetSystemTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, SetPriorityClass};
use windows::Win32::UI::Shell::{FOLDERID_Videos, KF_FLAG_DEFAULT, SHGetKnownFolderPath, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, SW_RESTORE, SW_SHOWNORMAL, SetForegroundWindow, ShowWindow};
use windows::core::{HSTRING, w};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::platform::windows::{IconExtWindows, WindowAttributesExtWindows};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::{Icon, Window, WindowId, WindowLevel};
use wry::{MemoryUsageLevel, Rect, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows, WebViewExtWindows};

const COMMANDS: &str = "commands.txt";
/// Says what was going on, and is removed when Orbyte closes normally. Finding it means a crash.
const PROFILES: &str = "profiles.json";
const SESSION: &str = "session.json";
/// Where updates are published, and the key they're signed with. Set by release.cfg when building.
const UPDATE: Option<(&str, &str)> = match (option_env!("ORBYTE_UPDATE_URL"), option_env!("ORBYTE_UPDATE_KEY")) {
    (Some(u), Some(k)) if !u.is_empty() && !k.is_empty() => Some((u, k)),
    _ => None,
};
/// Plugins, one folder each.
pub fn plugins_dir() -> PathBuf {
    folder().join("plugins")
}
/// A file for a plugin's page: its own, or the helper script and style every plugin can use.
pub fn plugin_file(path: &str) -> Option<plugins::Reply> {
    match path {
        "/sdk.js" | "/sdk.css" => Some(plugins::Reply { mime: plugins::mime(path), policy: "default-src 'none'".into(), body: UI.get_file(format!("plugin{path}"))?.contents().to_vec() }),
        _ => plugins::serve(&plugins_dir(), path),
    }
}
/// What each plugin saved for itself.
fn plugin_data(id: &str) -> PathBuf {
    folder().join("plugin-data").join(format!("{id}.json"))
}
fn plugin_list() -> Value {
    let l = plugins::list(&plugins_dir()).into_iter().map(|(dir, m, at)| {
        let data: Value = m.as_ref().ok().and_then(|m| serde_json::from_slice(&std::fs::read(plugin_data(&m.id)).ok()?).ok()).unwrap_or(json!({}));
        json!({ "dir": dir, "at": at, "m": m.as_ref().ok(), "error": m.as_ref().err(), "data": data })
    });
    json!({ "t": "plugins", "l": l.collect::<Vec<_>>() })
}
/// Write out one of the plugins that come with Orbyte, renamed when it's a starting point.
fn plugin_copy(from: &str, rename: Option<(&str, &str)>) -> Result<String, String> {
    let d = UI.get_dir(format!("plugin/samples/{from}")).ok_or("That plugin isn't part of this Orbyte")?;
    let id = rename.map_or(from, |r| r.0);
    let to = plugins_dir().join(id);
    if to.exists() {
        return Err(format!("You already have a plugin called {id}"));
    }
    let bad = |e: std::io::Error| format!("Couldn't write the plugin: {e}");
    std::fs::create_dir_all(&to).map_err(bad)?;
    for f in d.files() {
        let name = f.path().file_name().unwrap_or_default();
        let mut b = f.contents().to_vec();
        if let (Some((id, title)), true) = (rename, name == "plugin.json") {
            let mut v: Value = serde_json::from_slice(&b).map_err(|e| e.to_string())?;
            (v["id"], v["name"], v["author"]) = (json!(id), json!(title), json!(""));
            b = serde_json::to_vec_pretty(&v).unwrap_or_default();
        }
        std::fs::write(to.join(name), b).map_err(bad)?;
    }
    if let (Some(_), Some(t)) = (rename, UI.get_file("plugin/orbyte.d.ts")) {
        std::fs::write(to.join("orbyte.d.ts"), t.contents()).map_err(bad)?;
    }
    Ok(id.into())
}
static UI: Dir = include_dir!("$CARGO_MANIFEST_DIR/../ui");

pub enum Ev {
    /// From the interface.
    Ipc(Value),
    /// To the interface.
    Emit(Value),
    Key(u32),
    /// Went behind another window (or was minimized), or came back in view.
    Covered,
    /// Has been out of sight for a minute.
    Rest,
    /// A page's program stopped, and whether it took the whole browser with it.
    Gone(Who, bool),
    Rebuild(u8),
    Quit,
}

#[derive(Clone, Debug)]
pub enum Who {
    Main,
    Dock(String),
}

pub fn folder() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("Orbyte")
}
/// Where the profile in use keeps its scenes, settings, chat commands, backups and stinger.
pub fn home() -> PathBuf {
    home_of(&accounts::profile())
}
fn home_of(profile: &str) -> PathBuf {
    if profile == "main" { folder() } else { folder().join("profiles").join(profile) }
}
/// Each profile has its own, and the rest is shared.
fn place(name: &str) -> PathBuf {
    if ["studio.json", "accounts.json"].contains(&name) { home() } else { folder() }
}
/// Browser data for docks and page windows, so each profile stays signed in to its own accounts.
fn pages_of(profile: &str) -> PathBuf {
    let d = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Orbyte");
    if profile == "main" { d.join("windows") } else { d.join(format!("windows-{profile}")) }
}
/// A Lottie source's animation file.
pub fn lottie(id: &str) -> PathBuf {
    let id: String = id.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    folder().join("lottie").join(format!("{id}.json"))
}
pub fn videos() -> PathBuf {
    unsafe {
        SHGetKnownFolderPath(&FOLDERID_Videos, KF_FLAG_DEFAULT, None)
            .ok()
            .and_then(|p| {
                let s = p.to_string().ok();
                windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as _));
                s
            })
            .map(PathBuf::from)
            .unwrap_or_else(folder)
            .join("Orbyte")
    }
}
fn local() -> SYSTEMTIME {
    unsafe { GetLocalTime() }
}
pub fn stamp() -> String {
    let t = local();
    format!("Orbyte {:04}-{:02}-{:02} {:02}.{:02}.{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
}
pub fn open(what: &str) {
    unsafe {
        ShellExecuteW(None, w!("open"), &HSTRING::from(what), None, None, SW_SHOWNORMAL);
    }
}
fn save(name: &str, v: &Value) {
    let dir = place(name);
    let _ = std::fs::create_dir_all(&dir);
    let (tmp, to) = (dir.join(format!("{name}.tmp")), dir.join(name));
    if std::fs::write(&tmp, serde_json::to_vec_pretty(v).unwrap_or_default()).is_ok() {
        let _ = std::fs::rename(tmp, to);
    }
}
fn load(name: &str) -> Value {
    std::fs::read(place(name).join(name)).ok().and_then(|d| serde_json::from_slice(&d).ok()).unwrap_or(Value::Null)
}

// ── Backups of scenes and settings (never keys, which aren't in these files) ──

const KEEP_BACKUPS: usize = 30;
/// Newest first.
fn backups() -> Vec<PathBuf> {
    let mut v: Vec<_> = std::fs::read_dir(home().join("backups")).into_iter().flatten().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
    v.sort();
    v.reverse();
    v
}
fn backup(v: &Value) {
    if v["S"]["scenes"].as_array().is_none_or(|s| s.is_empty()) {
        return;
    }
    let (dir, old) = (home().join("backups"), backups());
    let d = serde_json::to_vec_pretty(v).unwrap_or_default();
    if old.first().is_some_and(|p| std::fs::read(p).is_ok_and(|x| x == d)) {
        return;
    }
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(dir.join(format!("{}.json", stamp().trim_start_matches("Orbyte "))), d);
    old.iter().skip(KEEP_BACKUPS - 1).for_each(|p| {
        let _ = std::fs::remove_file(p);
    });
}
/// Saved settings, or the newest good backup if the file was damaged.
fn load_studio(log: &orbyte_core::Logger) -> Value {
    let v = load("studio.json");
    if !v.is_null() || !home().join("studio.json").exists() {
        return v;
    }
    let b = backups().iter().find_map(|p| serde_json::from_slice(&std::fs::read(p).ok()?).ok());
    log(format!("Settings were damaged, backup used: {}", b.is_some()));
    b.unwrap_or_default()
}

/// Only one Orbyte at a time. After an update or crash the old one may need a moment to close.
fn only_one(patient: bool) -> Option<HANDLE> {
    let t = Instant::now();
    loop {
        let h = unsafe { CreateMutexW(None, false, w!("Local\\OrbyteStudio")) }.ok()?;
        if unsafe { GetLastError() } != ERROR_ALREADY_EXISTS {
            return Some(h);
        }
        unsafe {
            let _ = windows::Win32::Foundation::CloseHandle(h);
            if !patient || t.elapsed() > Duration::from_secs(10) {
                if let Ok(w) = FindWindowW(None, w!("Orbyte")) {
                    let _ = ShowWindow(w, SW_RESTORE);
                    let _ = SetForegroundWindow(w);
                }
                return None;
            }
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

pub fn logger() -> orbyte_core::Logger {
    let _ = std::fs::create_dir_all(folder());
    let path = folder().join("orbyte.log");
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > 2_000_000) {
        let _ = std::fs::rename(&path, folder().join("orbyte.old.log"));
    }
    let file = Mutex::new(std::fs::OpenOptions::new().create(true).append(true).open(path).ok());
    Arc::new(move |m: String| {
        use std::io::Write;
        let t = local();
        if let Some(f) = file.lock().unwrap().as_mut() {
            let _ = writeln!(f, "{:02}:{:02}:{:02} {m}", t.wHour, t.wMinute, t.wSecond);
        }
    })
}

/// A website or local page laid over its dock. It has no way to talk to Orbyte.
struct DockPage {
    view: WebView,
    src: (String, String),
    show: bool,
}

struct App {
    proxy: EventLoopProxy<Ev>,
    log: orbyte_core::Logger,
    web: Option<WebView>,
    context: WebContext,
    window: Option<Window>,
    studio: Option<Studio>,
    accounts: Accounts,
    twitch: Arc<tokio::sync::Mutex<Option<Twitch>>>,
    youtube: Arc<tokio::sync::Mutex<Option<YouTube>>>,
    kick: Arc<tokio::sync::Mutex<Option<Kick>>>,
    posting: Arc<tokio::sync::Mutex<()>>,
    signing: Arc<AtomicBool>,
    keys: Option<GlobalHotKeyManager>,
    bound: HashMap<u32, (HotKey, String)>,
    latest: Value,
    dirty: Option<Instant>,
    /// commands.txt as last read or written, to notice edits made in Notepad.
    commands: Arc<Mutex<String>>,
    pages: Option<Web>,
    page_list: Vec<orbyte_core::state::Page>,
    /// Running connections, by name.
    feeds: HashMap<&'static str, tokio::task::JoinHandle<()>>,
    live: Arc<AtomicBool>,
    /// What the phone remote shows.
    glance: Arc<Mutex<String>>,
    /// Web pages in their own windows, such as a site's chat.
    pops: Vec<(Window, WebView)>,
    pop_context: WebContext,
    /// Web pages shown inside docks, by dock.
    docks: HashMap<String, DockPage>,
    /// The pages are asleep because nobody can see them.
    asleep: bool,
    /// When the interface last had to be brought back.
    falls: Vec<Instant>,
    /// When the stream and the recording began, for a page that comes back.
    began: [Option<Instant>; 2],
    paused: bool,
    marks: Arc<Mutex<Marks>>,
    /// This stream's list of marks, whether it goes to Twitch, and whether Twitch has refused a marker.
    stream: (PathBuf, bool, Arc<AtomicBool>),
    /// What viewers see in studio mode.
    air: Value,
    back: Value,
    profiles: Profiles,
    /// What the interface starts from. It reads this as boot.js each time it loads.
    boot: Arc<Mutex<String>>,
    /// The site and key found while importing from OBS, until you say yes to them.
    obs_site: Option<Value>,
    session: Value,
    crashed: Value,
    fresh: Option<update::Manifest>,
}

pub fn run() {
    let log = logger();
    let why = crate::crash::last();
    crate::crash::watch(log.clone());
    log(format!("Orbyte {} started", env!("CARGO_PKG_VERSION")));
    let Some(_one) = only_one(std::env::args().any(|a| a == "--restarted")) else { return };
    unsafe {
        // A little ahead of ordinary programs, so a busy game doesn't delay the stream.
        let _ = SetPriorityClass(GetCurrentProcess(), ABOVE_NORMAL_PRIORITY_CLASS);
        let _ = RegisterApplicationRestart(w!("--restarted"), REGISTER_APPLICATION_RESTART_FLAGS(0));
    }
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::remove_file(exe.with_file_name("orbyte.old.exe")); // left by an update
    }
    let profiles: Profiles = serde_json::from_value::<Profiles>(load(PROFILES)).unwrap_or_default().ready();
    accounts::use_profile(&profiles.active);
    let mut crashed = load(SESSION);
    if crashed.is_object() {
        crashed["why"] = json!(why);
    }
    let el = EventLoop::<Ev>::with_user_event().build().expect("event loop");
    let proxy = el.create_proxy();
    let p = proxy.clone();
    GlobalHotKeyEvent::set_event_handler(Some(move |e: GlobalHotKeyEvent| {
        if e.state == HotKeyState::Pressed {
            let _ = p.send_event(Ev::Key(e.id));
        }
    }));
    let web_data = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Orbyte").join("webview");
    let l2 = log.clone();
    let mut app = App {
        proxy,
        log,
        web: None,
        pop_context: WebContext::new(Some(pages_of(&profiles.active))),
        context: WebContext::new(Some(web_data)),
        window: None,
        studio: None,
        accounts: serde_json::from_value::<Accounts>(load("accounts.json")).unwrap_or_default().ready(),
        twitch: Default::default(),
        youtube: Arc::new(tokio::sync::Mutex::new(accounts::login("youtube-signin").map(YouTube::new))),
        kick: Arc::new(tokio::sync::Mutex::new(accounts::login("kick-signin").map(Kick::new))),
        posting: Default::default(), signing: Default::default(),
        keys: GlobalHotKeyManager::new().ok(),
        bound: HashMap::new(),
        latest: load_studio(&l2),
        dirty: None,
        commands: Arc::new(Mutex::new(read_commands().unwrap_or_default())),
        pages: None,
        page_list: vec![],
        feeds: HashMap::new(),
        live: Default::default(),
        glance: Arc::new(Mutex::new("{}".into())),
        pops: vec![],
        docks: HashMap::new(),
        asleep: false,
        falls: vec![],
        began: [None; 2],
        paused: false,
        marks: Default::default(),
        stream: Default::default(),
        air: Value::Null,
        back: Value::Null,
        profiles,
        boot: Default::default(),
        obs_site: None,
        session: json!({}),
        crashed,
        fresh: None,
    };
    backup(&app.latest);
    save(SESSION, &app.session);
    let _ = el.run_app(&mut app);
}

fn read_commands() -> Option<String> {
    let d = std::fs::read(home().join(COMMANDS)).ok()?;
    Some(String::from_utf8_lossy(&d).trim_start_matches('\u{feff}').replace("\r\n", "\n"))
}

fn mime(p: &str) -> &'static str {
    match p.rsplit('.').next() {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}

/// Windows draws BGRA; image files decode to RGBA.
fn bgra(img: image::DynamicImage) -> (u32, u32, Vec<u8>) {
    let img = if img.width() > 4096 || img.height() > 4096 { img.thumbnail(4096, 4096) } else { img };
    let mut b = img.to_rgba8();
    b.chunks_exact_mut(4).for_each(|p| p.swap(0, 2));
    (b.width(), b.height(), b.into_raw())
}

impl ApplicationHandler<Ev> for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attr = Window::default_attributes().with_window_icon(logo(32)).with_taskbar_icon(logo(256)).with_title("Orbyte").with_inner_size(LogicalSize::new(1440, 900)).with_min_inner_size(LogicalSize::new(960, 620)).with_transparent(true).with_clip_children(false);
        let win = match el.create_window(attr) {
            Ok(w) => w,
            Err(e) => {
                (self.log)(format!("No window: {e}"));
                return el.exit();
            }
        };
        let size = win.inner_size();
        let hwnd = match win.window_handle().map(|h| h.as_raw()) {
            Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
            _ => return el.exit(),
        };
        let p = self.proxy.clone();
        let emit = Box::new(move |v| {
            let _ = p.send_event(Ev::Emit(v));
        });
        match Studio::start(hwnd, (size.width, size.height), emit, self.log.clone()) {
            Ok(s) => self.studio = Some(s),
            Err(e) => {
                (self.log)(format!("Engine: {e}"));
                return el.exit();
            }
        }
        if let (Some(t), id) = (accounts::tokens(), self.accounts.client_id.clone()) {
            *self.twitch.try_lock().unwrap() = Some(Twitch::new(reqwest::Client::new(), id, t));
        }
        self.set_boot(false);
        let web = self.make_page(&win);
        match web {
            Ok(w) => self.web = Some(w),
            Err(e) => {
                (self.log)(format!("WebView2: {e}"));
                rfd::MessageDialog::new().set_title("Orbyte").set_description("Orbyte needs Microsoft Edge WebView2, which comes with Windows 11 and most Windows 10 PCs. Install the WebView2 Runtime from Microsoft, then open Orbyte again.").show();
                return el.exit();
            }
        }
        self.window = Some(win);
        self.title();
        self.load_sting(false);
        self.watch();
        self.pages = Some(Web::start(self.log.clone()));
        for f in ["twitch", "streamelements", "kick", "youtube"] {
            self.feed(f);
        }
        self.remote();
        note_version();
    }

    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, e: WindowEvent) {
        if let Some(i) = self.pops.iter().position(|p| p.0.id() == id) {
            match e {
                WindowEvent::Resized(s) if s.width > 0 && s.height > 0 => {
                    let _ = self.pops[i].1.set_bounds(Rect { position: PhysicalPosition::new(0, 0).into(), size: s.into() });
                }
                WindowEvent::CloseRequested => {
                    let (win, view) = self.pops.remove(i);
                    drop(view); // the page goes before its window
                    drop(win);
                }
                _ => {}
            }
            return;
        }
        match e {
            // Minimizing reports a size of zero. Passing that on would rebuild the whole layout twice.
            WindowEvent::Resized(s) if s.width > 0 && s.height > 0 => self.resize(s),
            WindowEvent::Focused(true) => {
                // Back in view at once, without waiting for the next check.
                if let Some(s) = &self.studio {
                    s.shared.hidden.store(false, Relaxed);
                }
                let slept = self.asleep;
                self.sleep();
                // A click on a page already gives that page the keyboard. Moving it again in the middle of the
                // click would close the menu being opened, or take the keyboard from the dock being clicked.
                if let (Some(w), true) = (&self.web, slept || !self.clicking_page()) {
                    let _ = w.focus();
                }
            }
            WindowEvent::CloseRequested => {
                if self.studio.as_ref().is_some_and(|s| s.is_live() || s.is_recording()) {
                    self.send(json!({ "t": "confirm_close" }));
                } else {
                    self.quit(el);
                }
            }
            _ => {}
        }
    }

    fn user_event(&mut self, el: &ActiveEventLoop, e: Ev) {
        match e {
            Ev::Emit(v) => self.send(v),
            Ev::Key(id) => {
                if let Some((_, a)) = self.bound.get(&id) {
                    self.send(json!({ "t": "hotkey", "a": a }));
                }
            }
            Ev::Quit => self.quit(el),
            Ev::Covered => self.sleep(),
            Ev::Gone(who, all) => self.gone(who, all),
            Ev::Rebuild(n) => self.rebuild(n),
            Ev::Rest => {
                if let (Some(w), true) = (&self.web, self.asleep) {
                    let _ = w.set_memory_usage_level(MemoryUsageLevel::Low);
                }
            }
            Ev::Ipc(v) if v["t"] == "popout" => {
                if let Err(m) = self.popout(el, &v) {
                    self.send(json!({ "t": "toast", "m": m }));
                }
            }
            Ev::Ipc(v) => {
                if let Err(m) = self.ipc(&v) {
                    (self.log)(format!("{}: {m}", v["t"]));
                    self.send(json!({ "t": "toast", "m": m }));
                }
            }
        }
        if self.dirty.is_some_and(|t| t.elapsed() > Duration::from_secs(1)) {
            self.dirty = None;
            save("studio.json", &self.latest);
        }
    }
}

impl App {
    /// The interface: one page that fills the window.
    fn make_page(&mut self, win: &Window) -> wry::Result<WebView> {
        let boot = self.boot.clone();
        let p = self.proxy.clone();
        let web = WebViewBuilder::new_with_web_context(&mut self.context)
            .with_bounds(Rect { position: PhysicalPosition::new(0, 0).into(), size: win.inner_size().into() })
            .with_transparent(true)
            .with_devtools(cfg!(debug_assertions))
            // The first part is wry's own default. The rest keeps timers right while the interface sleeps.
            .with_additional_browser_args("--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,IntensiveWakeUpThrottling,CalculateNativeWinOcclusion --disable-background-timer-throttling --disable-renderer-backgrounding --disable-extensions --disable-component-update")
            .with_custom_protocol("orbyte".into(), move |_, req| {
                let path = req.uri().path().trim_start_matches('/');
                let path = if path.is_empty() { "index.html" } else { path };
                if path == "boot.js" {
                    let b = boot.lock().unwrap().clone().into_bytes();
                    return wry::http::Response::builder().header("Content-Type", mime(path)).header("Cache-Control", "no-store").body(Cow::Owned(b)).unwrap();
                }
                let (code, body) = UI.get_file(path).map_or((404, Cow::Borrowed(&b""[..])), |f| (200, Cow::Borrowed(f.contents())));
                wry::http::Response::builder().status(code).header("Content-Type", mime(path)).header("Cache-Control", "no-store").body(body).unwrap()
            })
            // Plugins: a separate address and a strict policy, shown in frames that can't touch this page.
            .with_custom_protocol("plug".into(), |_, req| {
                let path = req.uri().path();
                let r = plugin_file(path);
                let b = wry::http::Response::builder().status(if r.is_some() { 200 } else { 404 }).header("Cache-Control", "no-store").header("Access-Control-Allow-Origin", "*");
                match r {
                    Some(r) => b.header("Content-Type", r.mime).header("Content-Security-Policy", r.policy).body(Cow::Owned(r.body)).unwrap(),
                    None => b.body(Cow::Borrowed(&b""[..])).unwrap(),
                }
            })
            // Only Orbyte's own page may load; links open in your browser instead.
            .with_navigation_handler(|u| u.starts_with("http://orbyte.") || u.starts_with("https://orbyte.") || u.starts_with("orbyte:"))
            .with_new_window_req_handler(|u, _| {
                if u.starts_with("https://") {
                    open(&u);
                }
                wry::NewWindowResponse::Deny
            })
            .with_ipc_handler(move |r| {
                // Only from this page, never from a plugin's frame.
                if !r.uri().to_string().contains("://orbyte.localhost") && !r.uri().to_string().starts_with("orbyte:") {
                    return;
                }
                if let Ok(v) = serde_json::from_str(r.body()) {
                    let _ = p.send_event(Ev::Ipc(v));
                }
            })
            .with_url("orbyte://localhost/")
            .build_as_child(win)?;
        self.guard(&web, Who::Main);
        Ok(web)
    }
    /// Pages run in programs of their own, and those can crash or be stopped by Windows. Hear about it.
    fn guard(&self, v: &WebView, who: Who) {
        use webview2_com::{Microsoft::Web::WebView2::Win32::*, ProcessFailedEventHandler};
        let (p, log, mut token) = (self.proxy.clone(), self.log.clone(), 0);
        let h = ProcessFailedEventHandler::create(Box::new(move |_, a| {
            let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED;
            if let Some(a) = a {
                let _ = unsafe { a.ProcessFailedKind(&mut kind) };
            }
            log(format!("A part of the browser stopped: {who:?}, kind {}", kind.0));
            // The others (graphics, sound, a frame) come back by themselves.
            if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED || kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED {
                let _ = p.send_event(Ev::Gone(who.clone(), kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED));
            }
            Ok(())
        }));
        let _ = unsafe { v.webview().add_ProcessFailed(&h, &mut token) };
    }
    /// Brings a page back. Streams and recordings run in Orbyte itself, so they carry on meanwhile.
    fn gone(&mut self, who: Who, all: bool) {
        match who {
            Who::Main => {
                self.falls.retain(|t| t.elapsed() < Duration::from_secs(120));
                self.falls.push(Instant::now());
                if self.falls.len() > 4 {
                    (self.log)("The interface keeps stopping".into());
                    let busy = self.studio.as_ref().is_some_and(|s| s.is_live() || s.is_recording());
                    if self.falls.len() == 5 {
                        let d = rfd::MessageDialog::new().set_title("Orbyte").set_description(if busy { "Orbyte's window keeps having a problem. Your stream or recording is still running. Close this message and then Orbyte when you're ready to stop." } else { "Orbyte's window keeps having a problem. Restart Orbyte. If that doesn't help, restart your PC." });
                        match &self.window { Some(w) => d.set_parent(w).show(), None => d.show() };
                    }
                    return;
                }
                self.set_back();
                if all {
                    self.web = None;
                    self.later(Ev::Rebuild(0));
                } else if let Some(w) = &self.web {
                    let _ = w.reload();
                }
            }
            Who::Dock(_) if all => {
                self.docks.clear();
                self.send(json!({ "t": "redock" }));
            }
            Who::Dock(id) => {
                if let Some(d) = self.docks.get(&id) {
                    let _ = d.view.reload();
                }
            }
        }
    }
    /// The browser needs a moment to close completely before it can start again.
    fn later(&self, e: Ev) {
        let p = self.proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(800));
            let _ = p.send_event(e);
        });
    }
    fn rebuild(&mut self, tries: u8) {
        let Some(win) = self.window.take() else { return };
        let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Orbyte").join("webview");
        self.context = WebContext::new(Some(dir));
        self.set_back();
        let r = self.make_page(&win);
        self.window = Some(win);
        match r {
            Ok(w) => {
                self.web = Some(w);
                self.asleep = false;
                self.sleep();
            }
            Err(e) => {
                (self.log)(format!("Opening the interface again: {e}"));
                if tries < 8 {
                    self.later(Ev::Rebuild(tries + 1));
                }
            }
        }
    }
    /// Like `set_boot`, for a page that comes back while Orbyte is running: it picks up where it was.
    fn set_back(&mut self) {
        self.crashed = Value::Null;
        let ms = |t: Option<Instant>| t.map(|t| t.elapsed().as_millis() as u64);
        let on = self.studio.as_ref().map_or((false, false), |s| (s.is_live(), s.is_recording()));
        self.back = json!({ "live": ms(self.began[0]).filter(|_| on.0), "rec": ms(self.began[1]).filter(|_| on.1), "paused": self.paused, "air": self.air, "marks": self.marks.lock().unwrap().now().collect::<Vec<_>>() });
        self.set_boot(false);
        self.back = Value::Null;
    }
    fn send(&self, v: Value) {
        if let Some(w) = &self.web {
            // JSON is valid JavaScript apart from two line separators
            let s = v.to_string().replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029");
            let _ = w.evaluate_script(&format!("window.__orbyte&&window.__orbyte({s})"));
        }
    }
    /// Puts the pages to sleep or wakes them, going by how things are now. The message that asked for it may
    /// have waited in line while you came back, so it only says that something changed.
    fn sleep(&mut self) {
        let on = self.studio.as_ref().is_some_and(|s| s.shared.hidden.load(Relaxed));
        if on == self.asleep {
            return;
        }
        self.asleep = on;
        if let Some(w) = &self.web {
            if !on {
                let _ = w.set_memory_usage_level(MemoryUsageLevel::Normal);
            }
            let _ = w.set_visible(!on);
        }
        for d in self.docks.values() {
            let _ = d.view.set_visible(d.show && !on);
        }
    }
    /// Is a mouse button down on one of our pages right now?
    fn clicking_page(&self) -> bool {
        use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON};
        use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, IsChild, WindowFromPoint};
        let Some(RawWindowHandle::Win32(h)) = self.window.as_ref().and_then(|w| w.window_handle().ok()).map(|h| h.as_raw()) else { return false };
        let mut at = Default::default();
        unsafe { [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].iter().any(|k| GetAsyncKeyState(k.0 as i32) < 0) && GetCursorPos(&mut at).is_ok() && IsChild(windows::Win32::Foundation::HWND(h.hwnd.get() as _), WindowFromPoint(at)).as_bool() }
    }
    /// A file window that belongs to Orbyte's, so it can't get lost behind it.
    fn files(&self) -> rfd::FileDialog {
        let d = rfd::FileDialog::new();
        match &self.window {
            Some(w) => d.set_parent(w),
            None => d,
        }
    }
    fn resize(&mut self, s: PhysicalSize<u32>) {
        if let Some(w) = &self.web {
            let _ = w.set_bounds(Rect { position: PhysicalPosition::new(0, 0).into(), size: s.into() });
        }
        if let Some(st) = &self.studio {
            let _ = st.video.send(VideoMsg::Size(s.width, s.height));
        }
    }
    fn quit(&mut self, el: &ActiveEventLoop) {
        if !self.latest.is_null() {
            save("studio.json", &self.latest);
        }
        self.feeds.drain().for_each(|f| f.1.abort());
        self.pops.clear();
        self.docks.clear();
        if let Some(p) = self.pages.take() {
            p.send(Msg::Quit);
        }
        if let Some(mut s) = self.studio.take() {
            s.shutdown();
        }
        let _ = std::fs::remove_file(folder().join(SESSION));
        (self.log)("Closed".into());
        el.exit();
    }

    /// Runs a job on the background runtime; an error becomes a message on screen.
    fn job<F: Future<Output = Result<Option<Value>, String>> + Send + 'static>(&self, f: F) {
        let p = self.proxy.clone();
        if let Some(s) = &self.studio {
            s.rt.spawn(async move {
                let v = match f.await {
                    Ok(Some(v)) => v,
                    Ok(None) => return,
                    Err(m) => json!({ "t": "toast", "m": m }),
                };
                let _ = p.send_event(Ev::Emit(v));
            });
        }
    }
    /// The pages people keep in docks. The list holds every open one; the rest are closed.
    fn dock_pages(&mut self, v: &Value) -> Result<(), String> {
        let l = v["l"].as_array().cloned().unwrap_or_default();
        self.docks.retain(|id, _| l.iter().any(|d| d["id"] == id.as_str()));
        let mut bad = None;
        for d in l {
            let s = |k: &str| d[k].as_str().unwrap_or("").to_string();
            let (id, src) = (s("id"), (s("kind"), s("src")));
            if self.docks.get(&id).is_none_or(|p| p.src != src) {
                self.docks.remove(&id);
                match self.dock_page(&id, &src) {
                    Ok(view) => {
                        self.guard(&view, Who::Dock(id.clone()));
                        self.docks.insert(id.clone(), DockPage { view, src, show: false });
                    }
                    Err(m) => bad = Some(m),
                }
            }
            if let Some(p) = self.docks.get(&id) {
                let _ = p.view.zoom(d["zoom"].as_f64().unwrap_or(100.0).clamp(30.0, 200.0) / 100.0);
            }
        }
        bad.map_or(Ok(()), Err)
    }
    fn dock_page(&mut self, id: &str, (kind, src): &(String, String)) -> Result<WebView, String> {
        use orbyte_core::webdock;
        if id.is_empty() || !id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') {
            return Err("That dock can't be opened".into());
        }
        let win = self.window.as_ref().ok_or("Orbyte is still starting")?;
        // Each local page gets an address of its own, so docks can't read each other's saved data.
        let home = format!("dock://{id}.localhost/");
        let mut b = WebViewBuilder::new_with_web_context(&mut self.pop_context)
            .with_visible(false)
            .with_focused(false)
            .with_bounds(Rect { position: PhysicalPosition::new(0, 0).into(), size: PhysicalSize::new(10, 10).into() });
        let own = format!("http://dock.{id}.localhost/");
        if kind == "url" {
            if !webdock::allowed(src) {
                return Err("That link needs to start with https://".into());
            }
            b = b.with_url(src);
        } else {
            let (file, src) = (kind == "file", src.clone());
            if file && !std::path::Path::new(&src).is_file() {
                return Err(format!("{src} isn't there any more. Pick the file again."));
            }
            b = b.with_custom_protocol("dock".into(), move |_, req| {
                let path = req.uri().path();
                let r = if file { webdock::serve(std::path::Path::new(&src), path) } else { (path == "/").then(|| ("text/html; charset=utf-8", src.clone().into_bytes())) };
                let (code, kind, body) = r.map_or((404, "text/plain", vec![]), |(k, b)| (200, k, b));
                wry::http::Response::builder().status(code).header("Content-Type", kind).header("Cache-Control", "no-store").body(Cow::Owned(body)).unwrap()
            })
            .with_url(home);
        }
        b.with_navigation_handler(move |u| webdock::allowed(&u) || u.starts_with("about:") || u.starts_with(&own) || u.starts_with("dock://"))
            .with_new_window_req_handler(|u, _| {
                if u.starts_with("https://") {
                    open(&u);
                }
                wry::NewWindowResponse::Deny
            })
            .build_as_child(win)
            .map_err(|e| e.to_string())
    }
    /// Where each dock's page goes, and whether something is on top of it.
    fn dock_place(&mut self, v: &Value) {
        let covered = self.asleep;
        for d in v["l"].as_array().into_iter().flatten() {
            let Some(p) = self.docks.get_mut(d["id"].as_str().unwrap_or("")) else { continue };
            let r: Vec<f64> = d["r"].as_array().into_iter().flatten().filter_map(|n| n.as_f64()).collect();
            let (show, at) = (d["show"] == true, r.len() == 4 && r[2] >= 1.0 && r[3] >= 1.0);
            if at && show {
                let _ = p.view.set_bounds(Rect { position: PhysicalPosition::new(r[0] as i32, r[1] as i32).into(), size: PhysicalSize::new(r[2] as u32, r[3] as u32).into() });
            }
            if (show && at) != p.show {
                p.show = show && at;
                let _ = p.view.set_visible(p.show && !covered);
            }
        }
    }
    /// A page in its own window, for sites whose chat can't be read directly.
    fn popout(&mut self, el: &ActiveEventLoop, v: &Value) -> Result<(), String> {
        let (url, name) = (v["url"].as_str().unwrap_or(""), v["name"].as_str().unwrap_or("Web page"));
        if !url.starts_with("https://") {
            return Err("That link needs to start with https://".into());
        }
        let attr = Window::default_attributes().with_window_icon(logo(32)).with_taskbar_icon(logo(256)).with_title(name).with_inner_size(LogicalSize::new(420, 640)).with_window_level(if v["top"] == true { WindowLevel::AlwaysOnTop } else { WindowLevel::Normal });
        let win = el.create_window(attr).map_err(|e| e.to_string())?;
        let size = win.inner_size();
        let view = WebViewBuilder::new_with_web_context(&mut self.pop_context)
            .with_bounds(Rect { position: PhysicalPosition::new(0, 0).into(), size: size.into() })
            .with_navigation_handler(|u| u.starts_with("https://") || u.starts_with("about:"))
            .with_new_window_req_handler(|u, _| {
                if u.starts_with("https://") {
                    open(&u);
                }
                wry::NewWindowResponse::Deny
            })
            .with_url(url)
            .build_as_child(&win)
            .map_err(|e| e.to_string())?;
        self.pops.push((win, view));
        Ok(())
    }

    /// (Re)start one connection, or stop it when it isn't set up.
    fn feed(&mut self, name: &'static str) {
        if let Some(f) = self.feeds.remove(name) {
            f.abort();
        }
        let Some(rt) = self.studio.as_ref().map(|s| s.rt.clone()) else { return };
        let p = self.proxy.clone();
        let out: Out = Arc::new(move |v| {
            let _ = p.send_event(Ev::Emit(v));
        });
        let job = match name {
            "twitch" if accounts::tokens().is_some() => {
                let tw = self.twitch.clone();
                rt.spawn(async move {
                    feeds::twitch(tw, feeds::EVENTSUB, |t| { let _ = accounts::set_tokens(Some(&t.tokens)); }, out).await;
                })
            }
            "streamelements" => {
                let Some(t) = accounts::secret("streamelements") else { return };
                rt.spawn(feeds::streamelements(t, feeds::STREAMELEMENTS, out))
            }
            "kick" => {
                let Some(r) = self.accounts.kick_room else { return };
                rt.spawn(feeds::kick(r, feeds::KICK, out))
            }
            "youtube" => {
                let pass = if accounts::secret("youtube-signin").is_some() {
                    feeds::Pass::Login(self.youtube.clone())
                } else {
                    let (Some(key), false) = (accounts::secret("youtube-api"), self.accounts.youtube.is_empty()) else { return };
                    feeds::Pass::Key(key)
                };
                let y = feeds::YouTube { http: reqwest::Client::new(), base: feeds::YOUTUBE.into(), pass, channel: self.accounts.youtube.clone() };
                rt.spawn(y.run(self.live.clone(), out))
            }
            _ => return,
        };
        self.feeds.insert(name, job);
    }

    /// (Re)start the phone and Stream Deck remote, as saved in remote.json.
    fn remote(&mut self) {
        if let Some(f) = self.feeds.remove("remote") {
            f.abort();
        }
        let set = load("remote.json");
        let (on, phone) = (set["on"] == true, set["phone"] == true);
        let Some(rt) = self.studio.as_ref().map(|s| s.rt.clone()) else { return };
        if !on {
            return self.send(json!({ "t": "remote", "on": false, "phone": phone }));
        }
        let code = accounts::secret("remote").unwrap_or_else(|| {
            let c = remote::new_code();
            let _ = accounts::set_secret("remote", &c);
            c
        });
        let (p, p2, glance) = (self.proxy.clone(), self.proxy.clone(), self.glance.clone());
        let job = rt.spawn(async move {
            let _ = tokio::time::sleep(Duration::from_millis(200)).await; // the old one lets go of the port
            let l = match remote::listen(phone, remote::PORT).await {
                Ok(l) => l,
                Err(m) => {
                    let _ = p.send_event(Ev::Emit(json!({ "t": "remote", "on": false, "phone": phone, "error": m })));
                    return;
                }
            };
            let link = remote::address().filter(|_| phone).map(|a| format!("http://{a}:{}/?k={code}", remote::PORT));
            let qr = link.as_deref().map(remote::qr);
            let _ = p.send_event(Ev::Emit(json!({ "t": "remote", "on": true, "phone": phone, "link": link, "qr": qr, "deck": format!("http://127.0.0.1:{}/do/ACTION?k={code}", remote::PORT) })));
            let press = Arc::new(move |a| {
                let _ = p2.send_event(Ev::Emit(json!({ "t": "press", "a": a })));
            });
            remote::run(l, Remote { code, state: Arc::new(move || glance.lock().unwrap().clone()), press }).await;
        });
        self.feeds.insert("remote", job);
    }

    fn look_for_update(&self, tell: bool) {
        let Some((url, key)) = UPDATE else { return };
        self.job(async move {
            match update::look(&reqwest::Client::new(), url, key, env!("CARGO_PKG_VERSION")).await {
                Ok(Some(m)) => Ok(Some(json!({ "t": "update", "m": m }))),
                Ok(None) => Ok(Some(json!({ "t": "update_none" }))),
                Err(e) => Ok(tell.then(|| json!({ "t": "update_fail", "m": e }))),
            }
        });
    }

    /// Remember what's going on, so a crash can be picked up again.
    fn note(&mut self, k: &str, v: Value) {
        if let Some(i) = ["live", "rec"].iter().position(|x| *x == k) {
            self.began[i] = if v == true { self.began[i].or(Some(Instant::now())) } else { None };
            self.paused &= i == 0;
        }
        self.session[k] = v;
        save(SESSION, &self.session);
    }

    /// Writes down what the interface starts from.
    fn set_boot(&self, live: bool) {
        let b = json!({ "saved": self.latest, "accounts": self.accounts.public(), "version": env!("CARGO_PKG_VERSION"), "commands": read_commands(), "crashed": self.crashed, "updates": UPDATE.is_some(), "bench": load("bench.json"), "plugins": plugin_list()["l"], "camera": crate::camera::installed(), "profiles": self.profile_list(), "goLive": live, "back": self.back });
        *self.boot.lock().unwrap() = format!("window.__ORBYTE={b};");
    }
    fn profile_list(&self) -> Value {
        let list: Vec<Value> = self.profiles.list.iter().map(|p| {
            let a: Accounts = if p.id == self.profiles.active { self.accounts.clone() } else { std::fs::read(home_of(&p.id).join("accounts.json")).ok().and_then(|d| serde_json::from_slice(&d).ok()).unwrap_or_default() };
            let who: Vec<Value> = [("twitch", &a.login), ("youtube", &a.youtube_name), ("kick", &a.kick_name)].iter().filter(|w| !w.1.is_empty()).map(|w| json!([w.0, w.1])).collect();
            json!({ "id": p.id, "name": p.name, "color": p.color, "ask": p.ask, "who": who })
        }).collect();
        json!({ "active": self.profiles.active, "list": list, "keys": self.profiles.keys })
    }
    fn profiles_changed(&self) {
        save(PROFILES, &serde_json::to_value(&self.profiles).unwrap_or_default());
        self.title();
        self.send(json!({ "t": "profiles", "p": self.profile_list() }));
    }
    fn title(&self) {
        if let Some(w) = &self.window {
            w.set_title(&if self.profiles.list.len() > 1 { format!("Orbyte - {}", self.profiles.now().name) } else { "Orbyte".into() });
        }
    }
    /// Changes to another profile: its accounts, scenes and settings replace the ones in use.
    /// `end` finishes a running stream and recording first, and `live` goes live again after.
    fn profile_go(&mut self, id: &str, end: bool, live: bool) -> Result<(), String> {
        if !self.profiles.has(id) || id == self.profiles.active {
            return Ok(());
        }
        if self.signing.load(Relaxed) {
            return Err("Finish the sign-in that's open first".into());
        }
        let studio = self.studio.as_ref().ok_or("The engine isn't running")?;
        if (studio.is_live() || studio.is_recording()) && !end {
            return Err("End your stream or recording first".into());
        }
        // Wait for account work in progress. A Twitch or Kick sign-in that's just being renewed must
        // be saved to the profile it belongs to, or it stops working.
        let (tw, yt, kick, post) = (self.twitch.clone(), self.youtube.clone(), self.kick.clone(), self.posting.clone());
        let all = async { (tw.lock().await, yt.lock().await, kick.lock().await, post.lock().await) };
        let mut held = studio.rt.block_on(async { tokio::time::timeout(Duration::from_secs(8), all).await }).map_err(|_| "Still busy with your account. Try again in a few seconds.")?;
        if studio.is_recording() {
            if let Err(m) = studio.stop_recording() {
                (self.log)(format!("Recording: {m}"));
            }
        }
        studio.end_live();
        self.live.store(false, Relaxed);
        for f in ["twitch", "streamelements", "kick", "youtube"] {
            if let Some(f) = self.feeds.remove(f) {
                f.abort();
            }
        }
        // Anything still waiting for the old account finds nothing, instead of using the new one.
        (*held.0, *held.1, *held.2) = (None, None, None);
        if !self.latest.is_null() {
            save("studio.json", &self.latest);
            backup(&self.latest);
        }
        self.dirty = None;
        self.pops.clear();
        self.docks.clear();
        accounts::use_profile(id);
        self.profiles.active = id.into();
        save(PROFILES, &serde_json::to_value(&self.profiles).unwrap_or_default());
        drop(held);
        self.pop_context = WebContext::new(Some(pages_of(id)));
        self.accounts = serde_json::from_value::<Accounts>(load("accounts.json")).unwrap_or_default().ready();
        self.twitch = Arc::new(tokio::sync::Mutex::new(accounts::tokens().map(|t| Twitch::new(reqwest::Client::new(), self.accounts.client_id.clone(), t))));
        self.youtube = Arc::new(tokio::sync::Mutex::new(accounts::login("youtube-signin").map(YouTube::new)));
        self.kick = Arc::new(tokio::sync::Mutex::new(accounts::login("kick-signin").map(Kick::new)));
        self.posting = Default::default();
        self.latest = load_studio(&self.log);
        *self.commands.lock().unwrap() = read_commands().unwrap_or_default();
        self.crashed = Value::Null;
        self.note("live", json!(false));
        self.note("rec", json!(false));
        self.load_sting(false);
        self.title();
        self.set_boot(live);
        if let Some(w) = &self.web {
            w.reload().map_err(|e| e.to_string())?;
        }
        for f in ["twitch", "streamelements", "kick", "youtube"] {
            self.feed(f);
        }
        (self.log)(format!("Switched to profile {id}"));
        Ok(())
    }
    /// Sends the title and game to each site, and tells the interface how each one went.
    fn details(&self, sites: Vec<String>, title: String, game: Value, live: bool) {
        let (tw, y, k) = (self.twitch.clone(), self.youtube.clone(), self.kick.clone());
        if sites.is_empty() {
            return;
        }
        self.job(async move {
            let id = |site: &str| game["m"][site]["id"].as_str().unwrap_or("").to_string();
            let one = |site: String| {
                let (tw, y, k, title, game) = (tw.clone(), y.clone(), k.clone(), title.clone(), if site == "youtube" { game["name"].as_str().filter(|n| !n.is_empty()).map_or("", |n| games::youtube(n).0).to_string() } else { id(&site) });
                async move {
                    let r = match site.as_str() {
                        "twitch" => match tw.lock().await.as_mut() {
                            Some(t) => match ready(t).await { Ok(()) => t.set_details(&title, &game).await.map(|_| true), Err(e) => Err(e) },
                            None => return None,
                        },
                        "kick" => match k.lock().await.as_mut() {
                            Some(k) => match kick_ready(k).await { Ok(()) => k.set_details(&title, &game).await.map(|_| true), Err(e) => Err(e) },
                            None => return None,
                        },
                        "youtube" => match y.lock().await.as_mut() {
                            Some(y) => y.set_details(&title, &game).await,
                            None => return None,
                        },
                        _ => return None,
                    };
                    Some(match r {
                        Ok(now) => json!({ "site": site, "ok": true, "later": !now }),
                        Err(e) => json!({ "site": site, "ok": false, "error": e }),
                    })
                }
            };
            let mut r = vec![];
            for h in sites.into_iter().map(|s| tokio::spawn(one(s))).collect::<Vec<_>>() {
                r.extend(h.await.ok().flatten());
            }
            Ok(Some(json!({ "t": "details", "live": live, "r": r })))
        });
    }
    fn accounts_changed(&self) {
        save("accounts.json", &serde_json::to_value(&self.accounts).unwrap_or_default());
        self.send(json!({ "t": "accounts", "a": self.accounts.public() }));
    }

    fn ipc(&mut self, v: &Value) -> Result<(), String> {
        let text = |k: &str| v[k].as_str().unwrap_or("").to_string();
        let on = v["on"].as_bool().unwrap_or(false);
        if self.studio.is_none() {
            return Err("The engine isn't running".into());
        }
        if self.setup_ipc(v, &text, on)? {
            return Ok(());
        }
        let studio = self.studio.as_ref().unwrap();
        match v["t"].as_str().unwrap_or("") {
            // The page of the profile before may still be sending; its scenes don't belong here.
            "state" if v["p"].as_str().is_some_and(|p| p != self.profiles.active) => {}
            "state" => {
                // Studio mode: viewers see a frozen copy, listed first. What's saved stays clean.
                let mut raw = v["s"].clone();
                if let Some(a) = v["air"]["scenes"].as_array().filter(|a| !a.is_empty()) {
                    raw["studio"] = json!({ "on": true, "scene": raw["scene"] });
                    raw["scene"] = v["air"]["scene"].clone();
                    raw["scenes"] = a.iter().chain(v["s"]["scenes"].as_array().into_iter().flatten()).cloned().collect();
                    if v["air"]["cut"] == true {
                        raw["trans"] = json!("cut");
                    }
                }
                match serde_json::from_value::<orbyte_core::state::State>(raw) {
                    Ok(s) => {
                        let want = s.pages();
                        if let (Some(p), true) = (&self.pages, want != self.page_list) {
                            p.send(Msg::Pages(want.clone()));
                            self.page_list = want;
                        }
                        *studio.shared.state.write().unwrap() = Arc::new(s);
                        crate::bell::changed();
                    }
                    Err(e) => return Err(format!("Settings weren't understood: {e}")),
                }
                self.latest = json!({ "S": v["s"], "docks": v["docks"] });
                self.air = v["air"].clone();
                self.dirty.get_or_insert(Instant::now());
            }
            "layout" => {
                if let Ok(l) = serde_json::from_value(v["l"].clone()) {
                    let _ = studio.video.send(VideoMsg::Layout(l));
                }
            }
            // Text is drawn by the interface and arrives as a PNG.
            "image" => {
                let d = base64::engine::general_purpose::STANDARD.decode(text("data")).map_err(|e| e.to_string())?;
                let (w, h, b) = bgra(image::load_from_memory(&d).map_err(|e| e.to_string())?);
                let _ = studio.video.send(VideoMsg::Image(text("id"), w, h, b));
            }
            "load_image" => {
                let (id, path, tx) = (text("id"), text("path"), studio.video.clone());
                self.job(async move {
                    let img = tokio::task::spawn_blocking(move || image::open(&path).map(bgra).map_err(|_| format!("Couldn't open {path}"))).await.map_err(|e| e.to_string())??;
                    let _ = tx.send(VideoMsg::Image(id, img.0, img.1, img.2));
                    Ok(None)
                });
            }
            "pick_image" => {
                let f = self.files().add_filter("Pictures", &["png", "jpg", "jpeg", "webp", "gif", "bmp"]).pick_file();
                if let Some(p) = f {
                    let name = p.file_stem().unwrap_or_default().to_string_lossy().to_string();
                    self.send(json!({ "t": "picked", "id": text("id"), "path": p.to_string_lossy(), "name": name }));
                }
            }
            "lists" => self.job(async {
                let v = tokio::task::spawn_blocking(|| {
                    unsafe {
                        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
                    }
                    json!({ "t": "lists", "screens": capture::monitors(), "windows": capture::windows(), "cams": capture::cameras(), "devices": audio::list_devices(), "apps": audio::list_apps() })
                });
                v.await.map(Some).map_err(|e| e.to_string())
            }),
            "stream" if on => {
                let sites: Vec<String> = serde_json::from_value(v["sites"].clone()).unwrap_or_default();
                let (was, busy) = (studio.is_live(), studio.is_live() || studio.is_recording());
                if let Err(e) = studio.go_live(self.accounts.destinations(&sites, studio.state().splits_vod())) {
                    self.send(json!({ "t": "live", "on": false }));
                    return Err(e);
                }
                if let Some(d) = v["delay"].as_u64().filter(|d| *d > 0) {
                    studio.delay(d.min(3600), "Still"); // nothing has gone out yet, so it simply starts late
                }
                self.live.store(true, Relaxed);
                if !was {
                    self.stream = (videos().join(format!("{} stream marks.txt", stamp())), sites.iter().any(|s| s == "twitch"), Default::default());
                }
                if !busy {
                    self.marks.lock().unwrap().start_over();
                    self.send(json!({ "t": "marks", "l": [] }));
                }
                self.send(json!({ "t": "live", "on": true }));
                self.note("live", json!(true));
                // YouTube only shows a stream that has a page, so make one (or rename the one that's waiting).
                if accounts::secret("youtube-signin").is_some() && sites.iter().any(|s| s == "youtube") {
                    let (y, title, privacy) = (self.youtube.clone(), text("title"), self.accounts.public()["ytPrivacy"].as_str().unwrap_or("unlisted").to_string());
                    let category = v["game"]["name"].as_str().filter(|n| !n.is_empty()).map_or("", |n| games::youtube(n).0);
                    self.job(async move {
                        let mut y = y.lock().await;
                        let Some(y) = y.as_mut() else { return Ok(None) };
                        y.prepare(&title, &privacy, category).await.map(|url| Some(json!({ "t": "details", "live": true, "r": [{ "site": "youtube", "ok": true, "url": url }] }))).map_err(|e| format!("Your video is on its way to YouTube, but its page isn't ready. {e}"))
                    });
                }
                let rest: Vec<String> = sites.into_iter().filter(|s| s == "twitch" || s == "kick").collect();
                self.details(rest, text("title"), v["game"].clone(), true);
            }
            "stream" => {
                studio.end_live();
                self.live.store(false, Relaxed);
                self.note("live", json!(false));
                self.send(json!({ "t": "live", "on": false }));
            }
            "record" if on => {
                let busy = studio.is_live() || studio.is_recording();
                let r = if studio.is_recording() { Ok(()) } else { studio.record(videos().join(format!("{}.mp4", stamp()))) };
                if r.is_ok() && !busy {
                    self.marks.lock().unwrap().start_over();
                    self.send(json!({ "t": "marks", "l": [] }));
                }
                self.send(json!({ "t": "rec", "on": r.is_ok() }));
                self.note("rec", json!(r.is_ok()));
                r?;
            }
            "record" => {
                let r = studio.stop_recording();
                self.send(json!({ "t": "rec", "on": false, "path": r.as_ref().ok().and_then(|p| p.clone()) }));
                self.note("rec", json!(false));
                r?;
            }
            "zoom" => {
                if let Some(w) = &self.web {
                    let _ = w.zoom(v["z"].as_f64().unwrap_or(1.0).clamp(0.5, 3.0));
                }
            }
            "pause" => {
                studio.pause(on);
                self.paused = on;
            }
            "clip" => {
                let (secs, speed, play) = (v["secs"].as_u64().unwrap_or(30).clamp(3, 60), v["speed"].as_f64().unwrap_or(1.0), v["play"] == true);
                // Writing the file takes a moment, so it happens off the interface's thread.
                let (sh, tx) = (studio.shared.clone(), studio.video.clone());
                self.job(async move {
                    let base = videos().join("Clips").join(format!("{}.mp4", stamp().replace("Orbyte", if play { "Replay" } else { "Clip" })));
                    let files = tokio::task::spawn_blocking(move || crate::studio::clip(&sh, base, secs)).await.map_err(|e| e.to_string())??;
                    let first = files.iter().flatten().next().map(|p| p.to_string_lossy().to_string());
                    if play {
                        let _ = tx.send(VideoMsg::Replay(Some((files, speed))));
                    }
                    Ok(Some(json!({ "t": "clip", "play": play, "path": first })))
                });
            }
            "mark" => {
                let (rec, live) = studio.mark();
                if rec.is_none() && live.is_none() {
                    return Err("Start streaming or recording first".into());
                }
                let (id, saved, v2) = {
                    let mut m = self.marks.lock().unwrap();
                    let id = m.add(rec.as_ref().map(|r| (r.0.as_path(), r.1)), live.is_some().then_some(self.stream.0.as_path()));
                    (id, m.save(id), json!({ "t": "marks", "l": m.now().collect::<Vec<_>>(), "new": id }))
                };
                self.send(v2);
                if let Some(at) = live {
                    let (marks, tw, p, log) = (self.marks.clone(), self.twitch.clone(), self.proxy.clone(), self.log.clone());
                    let (twitch, told) = (self.stream.1 && v["twitch"] == true, self.stream.2.clone());
                    self.job(async move {
                        // Comes once the delay has passed. Nothing comes if Orbyte closes first.
                        let Ok(at) = at.await else { return Ok(None) };
                        let (saved, name, v) = {
                            let mut m = marks.lock().unwrap();
                            m.place(id, at.map_or(Spot::Skipped, Spot::At));
                            (m.save(id), m.get(id).map(|m| m.name.clone()).unwrap_or_default(), json!({ "t": "marks", "l": m.now().collect::<Vec<_>>() }))
                        };
                        let _ = p.send_event(Ev::Emit(v));
                        saved.map_err(|e| format!("Couldn't save the marks: {e}"))?;
                        if at.is_none() || !twitch {
                            return Ok(None);
                        }
                        // Twitch puts a marker where its stream is now, which is this moment for viewers.
                        let mut t = tw.lock().await;
                        let Some(t) = t.as_mut() else { return Ok(None) };
                        let r = match ready(t).await {
                            Ok(()) => t.marker(&name).await,
                            e => e,
                        };
                        let Err(e) = r else { return Ok(None) };
                        log(format!("Twitch marker: {e}"));
                        // Once is enough: it's usually a channel that doesn't keep its past streams.
                        if told.swap(true, Relaxed) { Ok(None) } else { Err(format!("Your mark is saved, but Twitch didn't add its marker. {e}")) }
                    });
                }
                saved.map_err(|e| format!("Couldn't save the marks: {e}"))?;
            }
            "mark_name" => {
                let id = v["id"].as_u64().unwrap_or(0);
                let mut m = self.marks.lock().unwrap();
                m.rename(id, &text("name"));
                let (saved, l) = (m.save(id), json!({ "t": "marks", "l": m.now().collect::<Vec<_>>() }));
                drop(m);
                self.send(l);
                saved.map_err(|e| format!("Couldn't save the marks: {e}"))?;
            }
            "stop_replay" => {
                let _ = studio.video.send(VideoMsg::Replay(None));
            }
            "delay" => studio.delay(v["s"].as_u64().unwrap_or(0).min(3600), &text("style")),
            "site_save" => {
                let id = self.accounts.save_site(v)?;
                self.accounts_changed();
                self.send(json!({ "t": "site", "id": id }));
            }
            "site_del" => {
                self.accounts.remove_site(&text("id"))?;
                self.accounts_changed();
            }
            "signin" => {
                let id = text("clientId").trim().to_string();
                if id.is_empty() {
                    return Err("Paste your Twitch Client ID first".into());
                }
                self.accounts.client_id = id.clone();
                self.accounts_changed();
                if self.signing.swap(true, Relaxed) {
                    return Ok(());
                }
                let (tw, busy, p) = (self.twitch.clone(), self.signing.clone(), self.proxy.clone());
                self.job(async move {
                    let r = sign_in(id, tw, p).await;
                    busy.store(false, Relaxed);
                    r
                });
            }
            "signed" => {
                self.accounts.login = text("login");
                self.accounts_changed();
                self.feed("twitch");
            }
            "signout" => {
                accounts::set_tokens(None)?;
                if let Some(f) = self.feeds.remove("twitch") {
                    f.abort();
                }
                self.accounts.login = String::new();
                let tw = self.twitch.clone();
                self.job(async move {
                    *tw.lock().await = None;
                    Ok(None)
                });
                self.accounts_changed();
            }
            // A stinger arrives picture by picture, is checked, and replaces the old one at the end.
            "sting" => {
                let (dir, tmp) = (home().join("stinger"), home().join("stinger.new"));
                let (i, n) = (v["i"].as_u64().unwrap_or(0), v["n"].as_u64().unwrap_or(0));
                if n == 0 || n > 120 || i >= n {
                    return Err("That stinger is too long. Keep it under 3 seconds.".into());
                }
                if i == 0 {
                    let _ = std::fs::remove_dir_all(&tmp);
                    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
                }
                let d = base64::engine::general_purpose::STANDARD.decode(text("data")).map_err(|e| e.to_string())?;
                std::fs::write(tmp.join(format!("{i:03}.webp")), d).map_err(|e| format!("Couldn't save the stinger: {e}"))?;
                if i + 1 == n {
                    let _ = std::fs::remove_dir_all(&dir);
                    std::fs::rename(&tmp, &dir).map_err(|e| format!("Couldn't save the stinger: {e}"))?;
                    self.load_sting(true);
                }
            }
            "commands" => {
                let t = text("text");
                *self.commands.lock().unwrap() = t.clone();
                let _ = std::fs::create_dir_all(home());
                std::fs::write(home().join(COMMANDS), t.replace("\r\n", "\n").replace('\n', "\r\n")).map_err(|e| format!("Couldn't save commands.txt: {e}"))?;
            }
            "open_commands" => open(&home().join(COMMANDS).to_string_lossy()),
            "chat" if text("site") == "youtube" => {
                let (y, a, op, secs) = (self.youtube.clone(), text("a"), text("op"), v["secs"].as_u64().map(|n| n as u32));
                self.job(async move {
                    let mut y = y.lock().await;
                    let y = y.as_mut().ok_or("Sign in with YouTube first, in Settings, Connections")?;
                    match op.as_str() {
                        "say" => y.say(&a).await?,
                        "delete" => y.delete(&a).await?,
                        "timeout" => y.ban(&a, Some(secs.unwrap_or(600))).await?,
                        "ban" => y.ban(&a, None).await?,
                        _ => return Err("YouTube doesn't let apps do that. Use YouTube Studio.".into()),
                    }
                    Ok(None)
                });
            }
            "chat" if text("site") == "kick" => {
                let (k, a, op, secs) = (self.kick.clone(), text("a"), text("op"), v["secs"].as_u64().map(|n| n as u32));
                self.job(async move {
                    let mut k = k.lock().await;
                    let k = k.as_mut().ok_or("Sign in with Kick first, in Settings, Connections")?;
                    kick_ready(k).await?;
                    match op.as_str() {
                        "say" => k.say(&a).await?,
                        "delete" => k.delete(&a).await?,
                        "timeout" => k.ban(&a, Some(secs.unwrap_or(600))).await?,
                        "ban" => k.ban(&a, None).await?,
                        _ => return Err("Kick doesn't let apps do that. Use your Kick dashboard.".into()),
                    }
                    Ok(None)
                });
            }
            "chat" => {
                let (tw, op, a, why, secs, set) = (self.twitch.clone(), text("op"), text("a"), text("why"), v["secs"].as_u64().unwrap_or(600) as u32, v["set"].clone());
                self.job(async move {
                    let mut t = tw.lock().await;
                    let t = t.as_mut().ok_or("Sign in with Twitch first, in Settings, Streaming")?;
                    ready(t).await?;
                    match op.as_str() {
                        "say" => t.say(&a).await?,
                        "delete" => t.delete(&a).await?,
                        "timeout" => t.ban(&a, Some(secs.clamp(1, 1_209_600))).await?,
                        "warn" => t.warn(&a, &why).await?,
                        "clear" => t.clear().await?,
                        "announce" => t.announce(&a).await?,
                        "shout" => t.shout(&a).await?,
                        "modes" => return t.modes(set.is_object().then_some(set)).await.map(|m| Some(json!({ "t": "modes", "m": m }))),
                        "person" => return t.person(&a).await.map(|p| Some(json!({ "t": "person", "p": p }))),
                        "ban" => t.ban(&a, None).await?,
                        "unban" => t.unban(&a).await?,
                        _ => {}
                    }
                    Ok(None)
                });
            }
            "hotkeys" => self.hotkeys(&v["k"]),
            "recordings" => {
                let d = if text("which") == "clips" { videos().join("Clips") } else { videos() };
                let _ = std::fs::create_dir_all(&d);
                open(&d.to_string_lossy());
            }
            "log" => open(&folder().to_string_lossy()),
            "open" => {
                if text("url").starts_with("https://") {
                    open(&text("url"));
                }
            }
            "selftest" => {
                let exe = std::env::current_exe().map_err(|e| e.to_string())?;
                std::process::Command::new(exe).arg("--selftest").spawn().map_err(|e| e.to_string())?;
            }
            "quit" => {
                let _ = self.proxy.send_event(Ev::Quit);
            }
            other => return Err(format!("Unknown request {other}")),
        }
        Ok(())
    }

    /// Connections, imports, backups, updates and the remote. Returns true if it was one of these.
    fn setup_ipc(&mut self, v: &Value, text: &dyn Fn(&str) -> String, on: bool) -> Result<bool, String> {
        match v["t"].as_str().unwrap_or("") {
            "connect" => {
                let (src, value) = (text("src"), text("value").trim().to_string());
                match src.as_str() {
                    "kick" => {
                        self.accounts.kick_room = if value.is_empty() { None } else { Some(feeds::kick_room(&value).ok_or("That doesn't have a chat number in it. Copy the whole page Kick shows you.")?) };
                        self.accounts_changed();
                        self.feed("kick");
                    }
                    "streamelements" => {
                        accounts::set_secret("streamelements", &value)?;
                        self.accounts_changed();
                        self.feed("streamelements");
                    }
                    "youtube" => {
                        // An empty key keeps the old one; an empty channel disconnects.
                        self.accounts.youtube = text("channel").trim().to_string();
                        if !value.is_empty() || self.accounts.youtube.is_empty() {
                            accounts::set_secret("youtube-api", &value)?;
                        }
                        self.accounts_changed();
                        self.feed("youtube");
                    }
                    _ => {}
                }
            }
            "site_signin" => {
                let app = sites::App { id: text("id").trim().into(), secret: text("secret").trim().into() };
                if app.id.is_empty() || app.secret.is_empty() {
                    return Err("Paste both the Client ID and the Client secret".into());
                }
                if self.signing.swap(true, Relaxed) {
                    return Err("Finish the sign-in that's already open first".into());
                }
                let (y, k, busy, p, yt) = (self.youtube.clone(), self.kick.clone(), self.signing.clone(), self.proxy.clone(), text("site") == "youtube");
                self.job(async move {
                    let l = Login { app, ..Default::default() };
                    let r = if yt { youtube_sign_in(l, y, &p).await } else { kick_sign_in(l, k, &p).await };
                    busy.store(false, Relaxed);
                    let _ = p.send_event(Ev::Emit(json!({ "t": "ycode", "code": null })));
                    r.map(|m| Some(json!({ "t": "toast", "m": m })))
                });
            }
            "site_signed" => {
                let yt = text("site") == "youtube";
                if yt {
                    self.accounts.youtube_name = text("name");
                } else {
                    self.accounts.kick_name = text("name");
                    if let Some(u) = v["url"].as_str() {
                        let have = self.accounts.sites.iter().any(|s| s.id == "kick");
                        self.accounts.save_site(&json!({ "id": if have { "kick" } else { "" }, "kind": "kick", "name": "Kick", "url": u, "key": v["key"] }))?;
                    }
                }
                self.accounts_changed();
                self.feed(if yt { "youtube" } else { "kick" });
            }
            "site_signout" => {
                let yt = text("site") == "youtube";
                accounts::set_login(if yt { "youtube-signin" } else { "kick-signin" }, None)?;
                let (y, k) = (self.youtube.clone(), self.kick.clone());
                self.job(async move {
                    if yt { *y.lock().await = None } else { *k.lock().await = None }
                    Ok(None)
                });
                if yt { self.accounts.youtube_name.clear() } else { self.accounts.kick_name.clear() }
                self.accounts_changed();
                self.feed(if yt { "youtube" } else { "kick" });
            }
            // Emotes work without a sign-in once the channel's number is known (chat tells the interface).
            "emotes" => {
                let (tw, room) = (self.twitch.clone(), text("room"));
                if room.is_empty() || !room.bytes().all(|b| b.is_ascii_digit()) {
                    return Ok(true);
                }
                self.job(async move {
                    let (mut mine, mut badges) = (vec![], Default::default());
                    if let Some(t) = tw.lock().await.as_mut() {
                        if ready(t).await.is_ok() {
                            (mine, badges) = tokio::join!(t.emotes(), t.badges());
                        }
                    }
                    let l = orbyte_core::emotes::load(&reqwest::Client::new(), &Default::default(), &room, mine).await;
                    Ok(Some(json!({ "t": "emotes", "l": l, "b": badges })))
                });
            }
            "info" => {
                let want: Vec<String> = serde_json::from_value(v["sites"].clone()).unwrap_or_default();
                let (tw, y, k) = (self.twitch.clone(), self.youtube.clone(), self.kick.clone());
                self.job(async move {
                    let asked = |s: &str| want.iter().any(|w| w == s);
                    let mut l = vec![];
                    let mut add = |site: &str, r: Result<Value, String>| l.push(r.unwrap_or_else(|e| json!({ "site": site, "error": e })));
                    if asked("twitch") {
                        if let Some(t) = tw.lock().await.as_mut() {
                            add("twitch", match ready(t).await { Ok(()) => t.info().await, Err(e) => Err(e) });
                        }
                    }
                    if asked("youtube") {
                        if let Some(y) = y.lock().await.as_mut() {
                            add("youtube", y.info().await);
                        }
                    }
                    if asked("kick") {
                        if let Some(k) = k.lock().await.as_mut() {
                            add("kick", match kick_ready(k).await { Ok(()) => k.info().await, Err(e) => Err(e) });
                        }
                    }
                    Ok(Some(json!({ "t": "info", "l": l })))
                });
            }
            // Games from the first site that answers, for the search box.
            "games" => {
                let (tw, k, q) = (self.twitch.clone(), self.kick.clone(), text("q"));
                self.job(async move {
                    if let Some(t) = tw.lock().await.as_mut() {
                        ready(t).await?;
                        return t.games(&q).await.map(|l| Some(json!({ "t": "games", "q": q, "from": "twitch", "l": l })));
                    }
                    let mut k = k.lock().await;
                    let k = k.as_mut().ok_or("Sign in to Twitch or Kick first, in Settings")?;
                    kick_ready(k).await?;
                    k.games(&q).await.map(|l| Some(json!({ "t": "games", "q": q, "from": "kick", "l": l })))
                });
            }
            // The same game on the other sites.
            "game_match" => {
                let (tw, k, name, sites) = (self.twitch.clone(), self.kick.clone(), text("name"), serde_json::from_value::<Vec<String>>(v["sites"].clone()).unwrap_or_default());
                self.job(async move {
                    let mut m = serde_json::Map::new();
                    for site in sites {
                        let mut found: Vec<Game> = vec![];
                        let mut bad = None;
                        for q in games::searches(&name) {
                            let r = if site == "twitch" {
                                match tw.lock().await.as_mut() {
                                    Some(t) => match ready(t).await { Ok(()) => t.games(&q).await, Err(e) => Err(e) },
                                    None => break,
                                }
                            } else {
                                match k.lock().await.as_mut() {
                                    Some(k) => match kick_ready(k).await { Ok(()) => k.games(&q).await, Err(e) => Err(e) },
                                    None => break,
                                }
                            };
                            match r {
                                Ok(l) => l.into_iter().for_each(|g| if !found.iter().any(|f| f.id == g.id) { found.push(g) }),
                                Err(e) => bad = Some(e),
                            }
                            if games::best(&name, &found).is_some() {
                                break;
                            }
                        }
                        let mut a = games::answer(&name, found);
                        a["error"] = json!(bad.filter(|_| a["hit"].is_null()));
                        m.insert(site, a);
                    }
                    Ok(Some(json!({ "t": "game_match", "name": name, "m": m, "yt": games::youtube(&name).1 })))
                });
            }
            "details" => self.details(serde_json::from_value(v["sites"].clone()).unwrap_or_default(), text("title"), v["game"].clone(), false),
            "x_signin" => {
                let app = sites::App { id: text("id").trim().into(), ..Default::default() };
                if app.id.is_empty() {
                    return Err("Paste the Client ID from your X app".into());
                }
                if self.signing.swap(true, Relaxed) {
                    return Err("Finish the sign-in that's already open first".into());
                }
                let (busy, p) = (self.signing.clone(), self.proxy.clone());
                self.job(async move {
                    let mut x = sites::X::new(Login { app, ..Default::default() });
                    let r = x.sign_in(open).await;
                    busy.store(false, Relaxed);
                    r?;
                    accounts::set_login("x-signin", Some(&x.login))?;
                    let _ = p.send_event(Ev::Ipc(json!({ "t": "x_signed" })));
                    Ok(Some(json!({ "t": "toast", "m": "Signed in to X" })))
                });
            }
            "x_signed" => self.accounts_changed(),
            "x_signout" => {
                accounts::set_login("x-signin", None)?;
                self.accounts_changed();
            }
            "x_post" => {
                let (m, one, was) = (text("text"), self.posting.clone(), accounts::profile());
                if m.trim().is_empty() {
                    return Err("Write something to post first".into());
                }
                self.job(async move {
                    let _one = one.lock().await; // X swaps the sign-in each time it's renewed
                    if accounts::profile() != was {
                        return Ok(None); // the profile changed while this was waiting
                    }
                    let mut x = sites::X::new(accounts::login("x-signin").ok_or("Sign in to X first, in Settings, Connections")?);
                    if x.renew().await? {
                        accounts::set_login("x-signin", Some(&x.login))?;
                    }
                    x.post(&m).await?;
                    Ok(Some(json!({ "t": "x_posted" })))
                });
            }
            // Checks the webhook first, then keeps it on this thread, where the profile can't change halfway.
            "discord_link" => {
                let (link, was, p) = (text("url").trim().to_string(), accounts::profile(), self.proxy.clone());
                let d = sites::Discord::new(&link)?;
                self.job(async move {
                    let name = d.name().await?;
                    let _ = p.send_event(Ev::Ipc(json!({ "t": "discord_keep", "url": link, "name": name, "profile": was })));
                    Ok(None)
                });
            }
            "discord_keep" => {
                if text("profile") == accounts::profile() {
                    sites::Discord::new(&text("url"))?;
                    accounts::set_secret("discord-webhook", &text("url"))?;
                    self.accounts.discord_name = text("name");
                    self.accounts_changed();
                    self.send(json!({ "t": "discord_linked" }));
                }
            }
            "discord_unlink" => {
                accounts::set_secret("discord-webhook", "")?;
                self.accounts.discord_name.clear();
                self.accounts_changed();
            }
            "discord_post" => {
                let (m, ping, test, was) = (text("text"), text("ping"), v["test"] == true, accounts::profile());
                let link = accounts::secret("discord-webhook");
                self.job(async move {
                    let r = async {
                        if m.trim().is_empty() {
                            return Err("Write a message first".to_string());
                        }
                        sites::Discord::new(&link.ok_or("Connect Discord first, in Settings, Connections")?)?.post(&m, &ping).await
                    }
                    .await;
                    if accounts::profile() != was {
                        return Ok(None); // another profile is showing now
                    }
                    Ok(Some(json!({ "t": "discord_posted", "test": test, "error": r.err() })))
                });
            }
            "yt_privacy" => {
                self.accounts.youtube_privacy = text("p");
                self.accounts_changed();
            }
            "dock_set" => self.dock_pages(v)?,
            "dock_pos" => self.dock_place(v),
            "dock_reload" => {
                if let Some(d) = self.docks.get(&text("id")) {
                    let _ = d.view.reload();
                }
            }
            "profile_new" => {
                let id = self.profiles.add(&text("name"), &text("color"))?;
                let home = home_of(&id);
                std::fs::create_dir_all(&home).map_err(|e| format!("Couldn't make the profile: {e}"))?;
                let write = |n: &str, v: &Value| std::fs::write(home.join(n), serde_json::to_vec_pretty(v).unwrap_or_default());
                // Your Twitch app works for any account, so its Client ID comes along. Sign-ins and keys never do.
                let _ = write("accounts.json", &json!({ "client_id": self.accounts.client_id }));
                if v["copy"] == true && !self.latest.is_null() {
                    let a = &self.accounts;
                    write("studio.json", &orbyte_core::profiles::copy(&self.latest, &[&a.login, &a.kick_name, &a.youtube_name])).map_err(|e| format!("Couldn't copy your scenes: {e}"))?;
                    let _ = std::fs::copy(crate::app::home().join(COMMANDS), home.join(COMMANDS));
                    if let Ok(d) = std::fs::read_dir(crate::app::home().join("stinger")) {
                        let _ = std::fs::create_dir_all(home.join("stinger"));
                        d.flatten().for_each(|f| {
                            let _ = std::fs::copy(f.path(), home.join("stinger").join(f.file_name()));
                        });
                    }
                }
                self.profiles_changed();
                if v["go"] == true {
                    self.profile_go(&id, false, false)?;
                }
            }
            "profile_go" => self.profile_go(&text("id"), v["end"] == true, v["live"] == true)?,
            "profile_set" => {
                self.profiles.change(v);
                self.profiles_changed();
            }
            "profile_keys" => {
                self.profiles.keys = serde_json::from_value(v["k"].clone()).unwrap_or_default();
                save(PROFILES, &serde_json::to_value(&self.profiles).unwrap_or_default());
            }
            "profile_del" => {
                let id = text("id");
                if !self.profiles.has(&id) {
                    return Ok(true);
                }
                self.profiles.remove(&id)?;
                let a: Accounts = std::fs::read(home_of(&id).join("accounts.json")).ok().and_then(|d| serde_json::from_slice(&d).ok()).unwrap_or_default();
                accounts::forget(&id, &a);
                // remove() has checked that this isn't "main", whose home is the whole Orbyte folder.
                let _ = std::fs::remove_dir_all(home_of(&id));
                let _ = std::fs::remove_dir_all(pages_of(&id));
                self.profiles_changed();
            }
            "pick_dock" => {
                if let Some(p) = self.files().add_filter("Web pages", &["html", "htm"]).pick_file() {
                    self.send(json!({ "t": "picked_dock", "path": p.to_string_lossy(), "name": p.file_stem().unwrap_or_default().to_string_lossy() }));
                }
            }
            "pick_page" => {
                if let Some(p) = self.files().add_filter("Web pages", &["html", "htm"]).pick_file() {
                    self.send(json!({ "t": "picked_page", "path": p.to_string_lossy(), "name": p.file_stem().unwrap_or_default().to_string_lossy() }));
                }
            }
            // Pasted overlay code is kept as a file, so it isn't sent around with every change.
            "page_save" => {
                let f = own_page(&text("id"));
                let code = v["code"].as_str().unwrap_or("");
                if code.len() > 2_000_000 {
                    return Err("That code is too long. Save it as an HTML file and pick the file instead.".into());
                }
                std::fs::create_dir_all(f.parent().unwrap_or(&f)).and_then(|_| std::fs::write(&f, code)).map_err(|e| format!("Couldn't save the overlay: {e}"))?;
            }
            "page_read" => {
                let code = std::fs::read_to_string(own_page(&text("id"))).unwrap_or_default();
                self.send(json!({ "t": "page_code", "id": text("id"), "code": code }));
            }
            "pick_video" => {
                if let Some(p) = self.files().add_filter("Videos", &["mp4", "mov", "m4v", "mkv", "webm", "avi", "wmv"]).pick_file() {
                    self.send(json!({ "t": "picked_video", "id": text("id"), "path": p.to_string_lossy(), "name": p.file_stem().unwrap_or_default().to_string_lossy() }));
                }
            }
            "camera" => {
                let add = on;
                self.job(async move {
                    let r = tokio::task::spawn_blocking(move || crate::camera::ask(add)).await.map_err(|e| e.to_string())?;
                    Ok(Some(json!({ "t": "camera", "installed": crate::camera::installed(), "error": r.err() })))
                });
            }
            "plugins" => self.send(plugin_list()),
            "plugin_folder" => {
                let d = plugins_dir().join(if plugins::good_id(&text("id")) { text("id") } else { String::new() });
                let _ = std::fs::create_dir_all(&d);
                open(&d.to_string_lossy());
            }
            "plugin_new" => {
                let id = plugin_copy("starter", Some((&plugins::id_for(&text("name")), &text("name"))))?;
                self.send(plugin_list());
                self.send(json!({ "t": "plugin_made", "id": id }));
                open(&plugins_dir().join(id).to_string_lossy());
            }
            "plugin_sample" => {
                let id = plugin_copy(&text("id"), None)?;
                self.send(plugin_list());
                self.send(json!({ "t": "plugin_made", "id": id }));
            }
            "plugin_add" => {
                let Some(z) = self.files().add_filter("Orbyte plugin", &["zip"]).pick_file() else { return Ok(true) };
                self.job(async move {
                    let m = tokio::task::spawn_blocking(move || -> Result<_, String> {
                        let tmp = folder().join("plugin.new");
                        let _ = std::fs::remove_dir_all(&tmp);
                        std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
                        let r = untar(&z, &tmp).and_then(|_| plugins::install(&tmp, &plugins_dir()));
                        let _ = std::fs::remove_dir_all(&tmp);
                        r
                    });
                    let m = m.await.map_err(|e| e.to_string())??;
                    Ok(Some(json!({ "t": "plugin_added", "id": m.id, "l": plugin_list()["l"] })))
                });
            }
            "plugin_remove" => {
                let id = text("id");
                if plugins::good_id(&id) || plugins::list(&plugins_dir()).iter().any(|p| p.0 == id) {
                    std::fs::remove_dir_all(plugins_dir().join(&id)).map_err(|e| format!("Couldn't delete the plugin: {e}"))?;
                    let _ = std::fs::remove_file(plugin_data(&id));
                }
                self.send(plugin_list());
            }
            "plugin_data" => {
                let (id, d) = (text("id"), v["d"].to_string());
                if plugins::good_id(&id) && d.len() < 1 << 20 {
                    let p = plugin_data(&id);
                    let _ = std::fs::create_dir_all(p.parent().unwrap());
                    std::fs::write(p, d).map_err(|e| format!("Couldn't save the plugin's data: {e}"))?;
                }
            }
            "plugin_post" => {
                if let Some(p) = &self.pages {
                    p.send(Msg::Plugin(text("id"), v["m"].to_string()));
                }
            }
            "save_text" => {
                let ext = text("ext");
                if let Some(p) = self.files().set_file_name(text("name")).add_filter("File", &[ext.as_str()]).save_file() {
                    std::fs::write(p, text("text")).map_err(|e| format!("Couldn't save it: {e}"))?;
                    self.send(json!({ "t": "toast", "m": "Saved" }));
                }
            }
            "overlay" => {
                if let Some(p) = &self.pages {
                    p.send(Msg::Post(v["m"].to_string()));
                }
            }
            "reload_page" => {
                if let Some(p) = &self.pages {
                    p.send(Msg::Reload(text("id")));
                }
            }
            "lottie" => {
                let p = lottie(&text("id"));
                let _ = std::fs::create_dir_all(p.parent().unwrap());
                std::fs::write(p, v["data"].to_string()).map_err(|e| format!("Couldn't save the animation: {e}"))?;
            }
            "speed" => self.job(async {
                match speed::upload(&reqwest::Client::new(), speed::URL, 6.0).await {
                    Ok(m) => Ok(Some(json!({ "t": "speed", "mbps": m }))),
                    Err(e) => Ok(Some(json!({ "t": "speed", "error": e }))),
                }
            }),
            "glance" => *self.glance.lock().unwrap() = v["s"].to_string(),
            "remote" => {
                if v["renew"] == true {
                    accounts::set_secret("remote", "")?;
                }
                save("remote.json", &json!({ "on": on, "phone": v["phone"] }));
                self.remote();
            }
            "remote_show" => self.remote(),
            "obs_list" => {
                let dir = PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("obs-studio").join("basic").join("scenes");
                let l: Vec<Value> = std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).map(|p| json!({ "path": p.to_string_lossy(), "name": p.file_stem().unwrap_or_default().to_string_lossy().replace('_', " ") })).collect();
                self.send(json!({ "t": "obs_list", "l": l }));
            }
            "obs_import" => {
                let file = if v["pick"] == true { self.files().add_filter("OBS scene collection", &["json"]).pick_file() } else { Some(PathBuf::from(text("path"))) };
                let Some(file) = file else { return Ok(true) };
                let d: Value = std::fs::read(&file).ok().and_then(|d| serde_json::from_slice(&d).ok()).ok_or("That file couldn't be read")?;
                // Everything else is in OBS's profile, and its docks are in the program's own settings.
                let base = file.parent().and_then(|p| p.parent()).map(|p| p.to_path_buf()).unwrap_or_default();
                let read = |p: PathBuf| std::fs::read_to_string(p).unwrap_or_default();
                let app: String = ["user.ini", "global.ini"].iter().map(|f| read(base.parent().unwrap_or(&base).join(f)) + "\n").collect();
                let dir = base.join("profiles");
                let mut all: Vec<_> = std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|f| f.path()).filter_map(|p| Some((std::fs::metadata(p.join("basic.ini")).ok()?.modified().ok()?, p))).collect();
                all.sort();
                let used = obs::ini(&app, "Basic", "ProfileDir").filter(|n| !n.contains(['/', '\\', ':']) && *n != "..").map(|n| dir.join(n)).filter(|p| p.join("basic.ini").exists()).or(all.pop().map(|x| x.1)).unwrap_or_default();
                let got = |f: &str| serde_json::from_str(read(used.join(f)).trim_start_matches('\u{feff}')).unwrap_or(Value::Null);
                let from = obs::Profile { basic: read(used.join("basic.ini")), app, service: got("service.json"), encoder: got("streamEncoder.json") };
                backup(&self.latest);
                let mut r = obs::import(&d, &from)?;
                // The stream key stays here. The interface only hears which site it's for.
                self.obs_site = obs::site(&from.service);
                if let Some(x) = &self.obs_site {
                    r["site"] = json!({ "kind": x["kind"], "name": x["name"], "had": accounts::secret(x["kind"].as_str().unwrap_or("")).is_some() });
                }
                self.send(json!({ "t": "obs", "d": r }));
            }
            "obs_key" => {
                if let Some(x) = self.obs_site.take() {
                    let id = self.accounts.save_site(&x)?;
                    self.accounts_changed();
                    self.send(json!({ "t": "obs_key", "id": id }));
                }
            }
            "bench" => self.send(json!({ "t": "bench", "b": load("bench.json") })),
            "backups" => {
                let l: Vec<String> = backups().iter().filter_map(|p| Some(p.file_stem()?.to_string_lossy().to_string())).collect();
                self.send(json!({ "t": "backups", "l": l }));
            }
            "restore" => {
                let file = if v["pick"] == true { self.files().add_filter("Orbyte backup", &["json"]).pick_file() } else { backups().into_iter().find(|p| p.file_stem().is_some_and(|s| s.to_string_lossy() == text("name"))) };
                let Some(file) = file else { return Ok(true) };
                let d: Value = std::fs::read(&file).ok().and_then(|d| serde_json::from_slice(&d).ok()).filter(|d: &Value| d["S"]["scenes"].is_array()).ok_or("That isn't an Orbyte backup")?;
                backup(&self.latest);
                self.send(json!({ "t": "restored", "S": d["S"], "docks": d["docks"] }));
            }
            "export" => {
                let name = format!("{}.json", stamp().replace("Orbyte", "Orbyte scenes"));
                if let Some(p) = self.files().set_file_name(name).add_filter("Orbyte backup", &["json"]).save_file() {
                    std::fs::write(p, serde_json::to_vec_pretty(&self.latest).unwrap_or_default()).map_err(|e| format!("Couldn't save it: {e}"))?;
                    self.send(json!({ "t": "toast", "m": "Saved. Stream keys aren't in this file, so it's safe to share." }));
                }
            }
            "update_look" => self.look_for_update(v["quiet"] != true),
            "update_get" => {
                let (Some((_, key)), Ok(m)) = (UPDATE, serde_json::from_value::<update::Manifest>(v["m"].clone())) else { return Ok(true) };
                m.check(key)?;
                self.fresh = Some(m.clone());
                self.job(async move {
                    let got = async {
                        let d = update::download(&reqwest::Client::new(), &m).await?;
                        tokio::task::spawn_blocking(move || unpack(&d)).await.map_err(|e| e.to_string())?
                    };
                    Ok(Some(match got.await {
                        Ok(()) => json!({ "t": "update_ready" }),
                        Err(e) => json!({ "t": "update_fail", "m": e }),
                    }))
                });
            }
            "update_go" => {
                if self.studio.as_ref().is_some_and(|s| s.is_live() || s.is_recording()) {
                    return Err("End your stream or recording first".into());
                }
                if self.fresh.is_none() {
                    return Ok(true);
                }
                swap_in()?;
                let exe = std::env::current_exe().map_err(|e| e.to_string())?;
                std::process::Command::new(exe).arg("--restarted").spawn().map_err(|e| e.to_string())?;
                let _ = self.proxy.send_event(Ev::Quit);
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn load_sting(&self, tell: bool) {
        let Some(tx) = self.studio.as_ref().map(|s| s.video.clone()) else { return };
        self.job(async move {
            let n = tokio::task::spawn_blocking(move || {
                let mut files: Vec<_> = std::fs::read_dir(home().join("stinger")).ok()?.flatten().map(|f| f.path()).collect();
                files.sort();
                let pics: Vec<_> = files.iter().filter_map(|f| image::open(f).ok()).map(bgra).collect();
                let n = pics.len();
                tx.send(VideoMsg::Sting(pics)).ok()?;
                Some(n)
            });
            let n = n.await.ok().flatten().unwrap_or(0);
            Ok(tell.then(|| json!({ "t": "toast", "m": if n > 0 { "Stinger is ready. Switch scenes to see it." } else { "That stinger didn't load. Try another file." } })))
        });
    }

    /// Only combinations with Ctrl, Alt, Shift or Win, and F-keys, work while other apps are in
    /// front. Taking over a plain letter would stop you typing it anywhere.
    fn hotkeys(&mut self, map: &Value) {
        let Some(m) = &self.keys else { return };
        for (k, _) in self.bound.drain().map(|x| x.1) {
            let _ = m.unregister(k);
        }
        let mut taken = Vec::new();
        for (action, combo) in map.as_object().into_iter().flatten() {
            let Some(c) = combo.as_str() else { continue };
            let last = c.rsplit('+').next().unwrap_or("");
            let fkey = last.len() > 1 && last.starts_with('F') && last[1..].chars().all(|c| c.is_ascii_digit());
            if !fkey && !["Ctrl+", "Alt+", "Win+"].iter().any(|p| c.contains(p)) {
                continue;
            }
            let Ok(k) = c.replace("Win", "Super").parse::<HotKey>() else { continue };
            match m.register(k) {
                Ok(()) => {
                    self.bound.insert(k.id(), (k, action.clone()));
                }
                Err(_) => taken.push(c.to_string()),
            }
        }
        if !taken.is_empty() {
            self.send(json!({ "t": "toast", "m": format!("Another program already uses {}", taken.join(", ")) }));
        }
        let ids: Vec<&String> = self.bound.values().map(|b| &b.1).collect();
        self.send(json!({ "t": "global", "a": ids }));
    }

    /// Once a second: status for the bottom bar, and which program is in front.
    fn watch(&self) {
        let Some(s) = &self.studio else { return };
        let me = match self.window.as_ref().and_then(|w| w.window_handle().ok()).map(|h| h.as_raw()) {
            Some(RawWindowHandle::Win32(h)) => h.hwnd.get(),
            _ => 0,
        };
        let (sh, p, commands) = (s.shared.clone(), self.proxy.clone(), self.commands.clone());
        s.rt.spawn(async move {
            let (mut cpu, mut frames, mut front, mut beat) = (Cpu::default(), 0, None, 0u32);
            let mut adapt: [Adapt; 2] = Default::default();
            let mut plugs = 0u64;
            let (mut own, mut used, mut room, mut pc) = (Own::default(), (0, 0), 0, None::<f64>);
            let (mut behind, mut slept) = (0u8, 0u32);
            loop {
                // Asleep, look more often: the window may be in view again without being the one in front.
                for _ in 0..5 {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    if sh.hidden.load(Relaxed) && !(sh.state.read().unwrap().eco && capture::covered(windows::Win32::Foundation::HWND(me as _))) {
                        sh.hidden.store(false, Relaxed);
                        behind = 0;
                        let _ = p.send_event(Ev::Covered);
                    }
                }
                beat += 1;
                let mine = windows::Win32::Foundation::HWND(me as _);
                let eco = sh.state.read().unwrap().eco && me != 0;
                // Sleep only after two seconds behind something, so switching windows doesn't blink.
                behind = if eco && capture::covered(mine) { behind.saturating_add(1) } else { 0 };
                let covered = behind >= 4 || behind > 0 && capture::minimized(mine);
                if sh.hidden.swap(covered, Relaxed) != covered {
                    let _ = p.send_event(Ev::Covered);
                }
                // Giving memory back makes the first seconds after waking slow, so wait until you've really left.
                slept = if covered { slept.saturating_add(1) } else { 0 };
                if slept == 120 {
                    let _ = p.send_event(Ev::Rest);
                }
                let now = capture::foreground();
                sh.away.store(now.as_ref().is_some_and(|n| !n.0.eq_ignore_ascii_case("orbyte.exe")), Relaxed);
                if now != front {
                    if let Some((exe, title)) = &now {
                        let _ = p.send_event(Ev::Emit(json!({ "t": "front", "exe": exe, "title": title })));
                    }
                    front = now;
                }
                if beat % 2 == 1 {
                    continue;
                }
                // Reading files can wait: a few seconds after starting, then every few seconds, and not during a game.
                let look = beat % 10 == 6 && !sh.away.load(Relaxed);
                if beat % 10 == 4 {
                    // An overlay's file may be moved or deleted while Orbyte is open.
                    let pages = sh.state.read().unwrap().pages();
                    for p in pages {
                        let Some(f) = crate::web::file_of(&p) else { continue };
                        sh.problem(&p.id, (!f.is_file()).then(|| "The HTML file isn't there any more. Pick it again in Source settings.".into()));
                    }
                }
                if beat % 20 == 2 {
                    room = free_gb();
                }
                // Notice edits, so a plugin reloads while it's being made.
                if look {
                    let now = plugins::list(&plugins_dir()).iter().fold(1u64, |a, x| a.wrapping_mul(31).wrapping_add(x.2 ^ x.0.len() as u64));
                    if std::mem::replace(&mut plugs, now) != now && plugs != 0 {
                        let _ = p.send_event(Ev::Emit(plugin_list()));
                    }
                }
                if let Some(t) = look.then(read_commands).flatten() {
                    let mut last = commands.lock().unwrap();
                    if *last != t {
                        last.clone_from(&t);
                        let _ = p.send_event(Ev::Emit(json!({ "t": "commands", "text": t })));
                    }
                }
                let lives: Vec<_> = sh.tracks.iter().enumerate().filter_map(|(i, t)| t.lock().unwrap().live.as_ref().map(|l| (i, l.live.clone()))).collect();
                for i in 0..2 {
                    if lives.iter().all(|l| l.0 != i) {
                        adapt[i] = Adapt::default();
                        sh.rate[i].store(100, Relaxed);
                    }
                }
                let (mut sites, mut delay, mut kbps, mut lost) = (vec![], json!(null), 0, 0);
                for (i, l) in &lives {
                    let (e, o) = l.status().await;
                    let late = o.iter().map(|x| x.behind_ms).max().unwrap_or(0);
                    let pct = adapt[*i].step(late, e.as_ref().map_or(0, |e| (e.delay_ms / 1000) as u32));
                    if sh.rate[*i].swap(pct, Relaxed) != pct {
                        (sh.log)(format!("Upload is {late} ms behind, using {pct}% of the bitrate"));
                    }
                    lost += l.lost();
                    if let (Some(e), true) = (e, delay.is_null()) {
                        delay = json!({ "ms": e.delay_ms, "lag": e.viewer_lag_ms, "busy": e.switching || e.ramping, "back": e.rewind_available_ms });
                    }
                    for x in o {
                        kbps += x.kbps;
                        lost += x.dropped;
                        sites.push(json!({ "name": x.name, "state": x.state, "error": x.error, "kbps": x.kbps }));
                    }
                }
                let ending = {
                    let mut d = sh.draining.lock().unwrap();
                    d.retain(|l| !l.done());
                    d.len()
                };
                let recs: Vec<String> = sh.tracks.iter().filter_map(|t| t.lock().unwrap().rec.as_ref().and_then(|r| r.error.clone())).collect();
                let f = sh.drawn.load(Relaxed);
                if beat % 4 == 0 {
                    used = own.look();
                }
                // Readings jump about, so show where they're heading. The first one covers the time since the PC started.
                let now = cpu.percent() as f64;
                if beat > 2 {
                    pc = Some(pc.map_or(now, |p| p + (now - p) * 0.3));
                }
                let [worst, total, rounds] = [0, 1, 2].map(|i| sh.work[i].swap(0, Relaxed));
                let v = json!({
                    "t": "status", "sites": sites, "delay": delay, "kbps": kbps, "ending": ending, "rate": sh.rate.iter().map(|r| r.load(Relaxed)).collect::<Vec<_>>(),
                    "dropped": sh.missed.load(Relaxed) + lost, "fps": f - frames, "cpu": pc.map(|p| p.round() as u32), "own": used.0 as f64 / 10.0, "ram": used.1, "work": total as f64 / rounds.max(1) as f64 / 1000.0, "worst": worst as f64 / 1000.0, "free": room, "lag": sh.lag.swap(0, Relaxed) as f64 / 1000.0,
                    "problems": *sh.problems.lock().unwrap(), "info": *sh.info.lock().unwrap(), "recError": recs.first(),
                });
                frames = f;
                if p.send_event(Ev::Emit(v)).is_err() {
                    return;
                }
            }
        });
    }
}

/// Orbyte's own icon, which the build puts inside the program.
fn logo(size: u32) -> Option<Icon> {
    Icon::from_resource(1, Some(PhysicalSize::new(size, size))).or_else(|_| Icon::from_resource(1, None)).ok()
}

/// Where code pasted for an overlay is kept. Only plain ids, so it can't point anywhere else.
pub fn own_page(id: &str) -> PathBuf {
    let id: String = id.chars().filter(|c| c.is_ascii_alphanumeric()).take(40).collect();
    folder().join("overlays").join(if id.is_empty() { "none" } else { &id }).join("index.html")
}

/// After an update, "Installed apps" in Windows should show the new version too.
fn note_version() {
    use windows::Win32::System::Registry::*;
    let key = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Orbyte");
    let (mut at, mut n) = ([0u16; 1024], 2048u32);
    let here = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.to_path_buf()));
    unsafe {
        // Only the copy that was installed, not one unzipped somewhere else.
        if RegGetValueW(HKEY_CURRENT_USER, key, w!("InstallLocation"), RRF_RT_REG_SZ, None, Some(at.as_mut_ptr() as _), Some(&mut n)).is_ok() && here.is_some_and(|h| h.as_os_str().eq_ignore_ascii_case(crate::capture::wide(&at))) {
            let v = HSTRING::from(env!("CARGO_PKG_VERSION"));
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, key, w!("DisplayVersion"), REG_SZ.0, Some(v.as_ptr() as _), (v.len() as u32 + 1) * 2);
        }
    }
}

fn update_dir() -> PathBuf {
    folder().join("update")
}
/// Unzip a checked update next to the settings. Windows comes with `tar`, which reads zips.
fn unpack(zip: &[u8]) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let (d, bad) = (update_dir(), |e: std::io::Error| format!("Couldn't unpack the update: {e}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).map_err(bad)?;
    let z = d.join("update.zip");
    std::fs::write(&z, zip).map_err(bad)?;
    let tar = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into())).join("System32").join("tar.exe");
    let ok = std::process::Command::new(tar).creation_flags(0x0800_0000).arg("-xf").arg(&z).arg("-C").arg(&d).status().map_err(bad)?.success();
    if ok && d.join("Orbyte").join("orbyte.exe").exists() { Ok(()) } else { Err("The update couldn't be unpacked".into()) }
}
/// Unzip a plugin someone downloaded. Windows' tar refuses paths that lead outside `to`.
fn untar(zip: &std::path::Path, to: &std::path::Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let tar = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into())).join("System32").join("tar.exe");
    let ok = std::process::Command::new(tar).creation_flags(0x0800_0000).arg("-xf").arg(zip).arg("-C").arg(to).status().is_ok_and(|s| s.success());
    if ok { Ok(()) } else { Err("That file couldn't be unzipped".into()) }
}
/// Put the new files in place. A running program can be renamed but not overwritten.
fn swap_in() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let (home, old) = (exe.parent().ok_or("No folder")?, exe.with_file_name("orbyte.old.exe"));
    let bad = |e: std::io::Error| format!("Orbyte's folder can't be changed ({e}). Download the new version yourself instead.");
    let _ = std::fs::remove_file(&old);
    std::fs::rename(&exe, &old).map_err(bad)?;
    let new = update_dir().join("Orbyte");
    if let Err(e) = std::fs::copy(new.join("orbyte.exe"), &exe) {
        let _ = std::fs::rename(&old, &exe);
        return Err(bad(e));
    }
    for f in std::fs::read_dir(&new).into_iter().flatten().flatten().filter(|f| f.file_name() != "orbyte.exe") {
        let _ = std::fs::copy(f.path(), home.join(f.file_name())); // unchanged files may be in use
    }
    let _ = std::fs::remove_dir_all(update_dir());
    Ok(())
}

/// Renew the sign-in when needed, and keep the new one.
async fn ready(t: &mut Twitch) -> Result<(), String> {
    if t.renew().await? {
        accounts::set_tokens(Some(&t.tokens))?;
    }
    Ok(())
}

async fn kick_ready(k: &mut Kick) -> Result<(), String> {
    if k.renew().await? {
        accounts::set_login("kick-signin", Some(&k.login))?;
    }
    Ok(())
}

async fn youtube_sign_in(l: Login, slot: Arc<tokio::sync::Mutex<Option<YouTube>>>, p: &EventLoopProxy<Ev>) -> Result<String, String> {
    let mut y = YouTube::new(l);
    let c = y.code().await?;
    let _ = p.send_event(Ev::Emit(json!({ "t": "ycode", "code": c.user_code, "url": c.url })));
    if c.url.starts_with("https://www.google.com/") {
        open(&c.url);
    }
    y.finish(&c).await?;
    accounts::set_login("youtube-signin", Some(&y.login))?;
    let name = y.login.name.clone();
    let key = y.key().await;
    *slot.lock().await = Some(y);
    let said = match key {
        Ok((_, k)) => {
            accounts::set_secret("youtube", &k)?;
            format!("Signed in to YouTube as {name}. Your stream key is set.")
        }
        Err(e) => format!("Signed in to YouTube as {name}. {e}"),
    };
    let _ = p.send_event(Ev::Ipc(json!({ "t": "site_signed", "site": "youtube", "name": name })));
    Ok(said)
}

async fn kick_sign_in(l: Login, slot: Arc<tokio::sync::Mutex<Option<Kick>>>, p: &EventLoopProxy<Ev>) -> Result<String, String> {
    let mut k = Kick::new(l);
    k.sign_in(open).await?;
    let c = k.channel().await?;
    accounts::set_login("kick-signin", Some(&k.login))?;
    let name = k.login.name.clone();
    *slot.lock().await = Some(k);
    let (url, key) = c.unzip();
    let got = key.is_some();
    let _ = p.send_event(Ev::Ipc(json!({ "t": "site_signed", "site": "kick", "name": name, "url": url, "key": key })));
    Ok(format!("Signed in to Kick as {name}.{}", if got { " Your stream key is set." } else { " Add your stream key in Settings, Streaming." }))
}

async fn sign_in(id: String, slot: Arc<tokio::sync::Mutex<Option<Twitch>>>, p: EventLoopProxy<Ev>) -> Result<Option<Value>, String> {
    let http = reqwest::Client::new();
    let done = async {
        let code = twitch::start_device(&http, &id).await?;
        let _ = p.send_event(Ev::Emit(json!({ "t": "code", "code": code.user_code })));
        if code.verification_uri.starts_with("https://www.twitch.tv/") {
            open(&code.verification_uri);
        }
        let tokens = twitch::finish_device(&http, &id, &code).await?;
        let t = Twitch::new(http.clone(), id.clone(), tokens);
        let key = t.stream_key().await?;
        accounts::set_tokens(Some(&t.tokens))?;
        accounts::set_secret("twitch", &key)?;
        let login = t.tokens.login.clone();
        *slot.lock().await = Some(t);
        let _ = p.send_event(Ev::Ipc(json!({ "t": "signed", "login": login })));
        Ok::<_, String>(())
    };
    let r = done.await;
    let _ = p.send_event(Ev::Emit(json!({ "t": "code", "code": null })));
    r.map(|_| Some(json!({ "t": "toast", "m": "Signed in with Twitch. Your stream key is set." })))
}

/// What Orbyte itself uses, counting the browser processes that draw its interface and pages.
#[derive(Default)]
struct Own {
    spent: HashMap<u32, u64>,
    at: Option<Instant>,
}
impl Own {
    /// (tenths of a percent of the whole processor, memory in MB)
    fn look(&mut self) -> (u32, u64) {
        let mut all: Vec<(u32, u32)> = vec![];
        unsafe {
            let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return (0, 0) };
            let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
            let mut ok = Process32FirstW(snap, &mut e).is_ok();
            while ok {
                all.push((e.th32ProcessID, e.th32ParentProcessID));
                ok = Process32NextW(snap, &mut e).is_ok();
            }
            let _ = windows::Win32::Foundation::CloseHandle(snap);
        }
        let mut mine = vec![std::process::id()];
        let mut i = 0;
        while i < mine.len() {
            let kids: Vec<u32> = all.iter().filter(|x| x.1 == mine[i] && !mine.contains(&x.0)).map(|x| x.0).collect();
            mine.extend(kids);
            i += 1;
        }
        let (mut ram, mut spent, mut now) = (0, 0, HashMap::new());
        let n = |f: FILETIME| (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64;
        for pid in mine {
            unsafe {
                let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { continue };
                let mut m = PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
                if K32GetProcessMemoryInfo(h, &mut m as *mut _ as *mut PROCESS_MEMORY_COUNTERS, m.cb).as_bool() {
                    ram += m.PrivateUsage as u64;
                }
                let (mut a, mut b, mut k, mut u) = Default::default();
                if GetProcessTimes(h, &mut a, &mut b, &mut k, &mut u).is_ok() {
                    let t = n(k) + n(u);
                    spent += t.saturating_sub(*self.spent.get(&pid).unwrap_or(&t));
                    now.insert(pid, t);
                }
                let _ = windows::Win32::Foundation::CloseHandle(h);
            }
        }
        self.spent = now;
        let wall = self.at.replace(Instant::now()).map_or(0.0, |t| t.elapsed().as_secs_f64());
        let cores = std::thread::available_parallelism().map_or(1, |c| c.get()) as f64;
        (if wall > 0.0 { (spent as f64 / 1e7 / wall / cores * 1000.0) as u32 } else { 0 }, ram >> 20)
    }
}

#[derive(Default)]
struct Cpu(u64, u64);
impl Cpu {
    /// Processor use of the whole PC since the last call.
    fn percent(&mut self) -> u32 {
        let (mut i, mut k, mut u) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
        if unsafe { GetSystemTimes(Some(&mut i), Some(&mut k), Some(&mut u)) }.is_err() {
            return 0;
        }
        let n = |f: FILETIME| (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64;
        let (idle, all) = (n(i), n(k) + n(u)); // kernel time includes idle time
        let (di, da) = (idle.saturating_sub(self.0), all.saturating_sub(self.1));
        *self = Cpu(idle, all);
        if da == 0 { 0 } else { ((da.saturating_sub(di)) * 100 / da) as u32 }
    }
}

fn free_gb() -> u64 {
    let d = videos();
    let root = d.ancestors().last().map(|p| p.to_path_buf()).unwrap_or(d);
    let mut n = 0;
    let _ = unsafe { GetDiskFreeSpaceExW(&HSTRING::from(root.as_os_str()), Some(&mut n), None, None) };
    n / 1_000_000_000
}
