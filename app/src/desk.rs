//! The clip editor's window. It has its own page and its own thread, both made when it opens. Closing
//! it ends them, so the editor costs nothing the rest of the time.
use crate::app::{Ev, UI, logo, mime, open};
use orbyte_core::clip::Desk;
use serde_json::{Value, json};
use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, mpsc};
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::platform::windows::WindowAttributesExtWindows;
use winit::window::Window;
use wry::{Rect, RequestAsyncResponder, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows};

pub struct Editor {
    // The page goes before its window.
    pub view: WebView,
    pub win: Window,
    max: bool,
    /// Set to stop the upload that's going on.
    pub stop: Arc<AtomicBool>,
}
impl Drop for Editor {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
    }
}

type Ask = (String, Option<String>, Vec<u8>, RequestAsyncResponder);

impl Editor {
    /// `about` is what the page needs to know: colors, sign-in name, whether you're live.
    pub fn start(el: &ActiveEventLoop, context: &mut WebContext, dir: PathBuf, about: Value, tell: EventLoopProxy<Ev>) -> Result<Editor, String> {
        let _ = std::fs::create_dir_all(&dir);
        let attr = Window::default_attributes().with_window_icon(logo(32)).with_taskbar_icon(logo(256)).with_title("Orbyte clips").with_inner_size(LogicalSize::new(1240, 780)).with_min_inner_size(LogicalSize::new(820, 560));
        let win = el.create_window(attr).map_err(|e| e.to_string())?;
        if let Ok(RawWindowHandle::Win32(h)) = win.window_handle().map(|h| h.as_raw()) {
            crate::frame::bare(h.hwnd.get(), true);
        }
        // Reading and writing files happens on a thread of its own, so a stream never waits for it.
        let (ask, asked) = mpsc::channel::<Ask>();
        std::thread::Builder::new()
            .name("clips".into())
            .spawn(move || {
                let mut desk = Desk::new(dir);
                while let Ok((path, range, body, to)) = asked.recv() {
                    let a = desk.ask(&path, range.as_deref(), &body);
                    let mut r = wry::http::Response::builder().status(a.code).header("Content-Type", a.kind).header("Cache-Control", "no-store").header("Accept-Ranges", "bytes");
                    if let Some((a, b, n)) = a.range {
                        r = r.header("Content-Range", format!("bytes {a}-{b}/{n}"));
                    }
                    if let Ok(r) = r.body(Cow::<[u8]>::Owned(a.body)) {
                        to.respond(r);
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        let boot = format!("window.__DESK={about}").replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029");
        let view = WebViewBuilder::new_with_web_context(context)
            .with_additional_browser_args(crate::app::BROWSER)
            .with_profile_name("clips")
            .with_bounds(Rect { position: PhysicalPosition::new(0, 0).into(), size: win.inner_size().into() })
            .with_background_color((5, 6, 7, 255))
            .with_asynchronous_custom_protocol("desk".into(), move |_, req, to| {
                let path = req.uri().path().trim_start_matches('/').to_string();
                if let Some(p) = path.strip_prefix("api/") {
                    let range = req.headers().get("range").and_then(|r| r.to_str().ok()).map(String::from);
                    let _ = ask.send((p.to_string(), range, req.body().clone(), to));
                    return;
                }
                let path = if path.is_empty() { "editor.html" } else { &path };
                let (code, body) = if path == "boot.js" { (200, Cow::Owned(boot.clone().into_bytes())) } else { UI.get_file(path).map_or((404, Cow::Borrowed(&b""[..])), |f| (200, Cow::Borrowed(f.contents()))) };
                if let Ok(r) = wry::http::Response::builder().status(code).header("Content-Type", mime(path)).header("Cache-Control", "no-store").body(body) {
                    to.respond(r);
                }
            })
            .with_navigation_handler(|u| u.starts_with("http://desk.") || u.starts_with("https://desk.") || u.starts_with("desk:"))
            .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
            .with_ipc_handler(move |r| {
                let from = r.uri().to_string();
                if !from.contains("://desk.localhost") && !from.starts_with("desk:") {
                    return;
                }
                if let Ok(v) = serde_json::from_str(r.body()) {
                    let _ = tell.send_event(Ev::Desk(v));
                }
            })
            .with_url("desk://localhost/")
            .build_as_child(&win)
            .map_err(|e| e.to_string())?;
        Ok(Editor { view, win, max: false, stop: Default::default() })
    }
    pub fn send(&self, v: Value) {
        let s = v.to_string().replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029");
        let _ = self.view.evaluate_script(&format!("window.__desk&&window.__desk({s})"));
    }
    pub fn resized(&mut self, s: winit::dpi::PhysicalSize<u32>) {
        let _ = self.view.set_bounds(Rect { position: PhysicalPosition::new(0, 0).into(), size: s.into() });
        let max = self.win.is_maximized();
        if max != self.max {
            self.max = max;
            self.send(json!({ "t": "max", "on": max }));
        }
    }
    /// The window's own buttons, except close.
    pub fn bar(&self, what: &str) {
        match what {
            "min" => self.win.set_minimized(true),
            "max" => self.win.set_maximized(!self.win.is_maximized()),
            "move" if crate::frame::held() => drop(self.win.drag_window()),
            "top" if crate::frame::held() => drop(self.win.drag_resize_window(winit::window::ResizeDirection::North)),
            _ => {}
        }
    }
}

/// Opens the folder with the file picked out, ready to drag.
pub fn show(p: &std::path::Path) {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{}\"", p.display())).spawn();
}
/// Where each site takes videos.
pub fn upload_page(site: &str) {
    let u = match site {
        "youtube" => "https://www.youtube.com/upload",
        "tiktok" => "https://www.tiktok.com/tiktokstudio/upload",
        "instagram" => "https://www.instagram.com/",
        _ => return,
    };
    open(u);
}
