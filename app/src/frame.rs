//! One bar at the top: Windows keeps its real frame (shadow, snapping, edges to resize by), but the
//! strip with the title goes, and the interface draws the buttons in its own bar.
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};
use windows::Win32::UI::Shell::{ABE_BOTTOM, ABE_LEFT, ABE_RIGHT, ABE_TOP, ABM_GETAUTOHIDEBAREX, ABM_GETSTATE, ABS_AUTOHIDE, APPBARDATA, DefSubclassProc, SHAppBarMessage, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::*;

/// Off only when the interface can't come back, so the window can still be moved and closed.
static BARE: AtomicBool = AtomicBool::new(false);

/// Takes Windows' title strip away, or brings it back.
pub fn bare(h: isize, on: bool) {
    let h = HWND(h as _);
    BARE.store(on, Relaxed);
    unsafe {
        let _ = SetWindowSubclass(h, Some(watch), 1, 0);
        // Makes Windows ask for the sizes again.
        let _ = SetWindowPos(h, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
    }
}

/// Is the main mouse button still down? A drag that starts after it's let go would stick to the mouse.
pub fn held() -> bool {
    unsafe {
        let k = if GetSystemMetrics(SM_SWAPBUTTON) != 0 { VK_RBUTTON } else { VK_LBUTTON };
        GetAsyncKeyState(k.0 as i32) < 0
    }
}

unsafe extern "system" fn watch(h: HWND, msg: u32, w: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
    unsafe {
        if msg != WM_NCCALCSIZE || w.0 == 0 || !BARE.load(Relaxed) {
            return DefSubclassProc(h, msg, w, l);
        }
        let p = l.0 as *mut NCCALCSIZE_PARAMS;
        let top = (*p).rgrc[0].top;
        let r = DefSubclassProc(h, msg, w, l); // the sides and the bottom, as Windows likes them
        if r.0 != 0 {
            return r;
        }
        let inside = &mut (*p).rgrc[0];
        inside.top = top;
        if IsZoomed(h).as_bool() {
            // A maximized window reaches past the screen by the size of its frame.
            let dpi = GetDpiForWindow(h);
            inside.top += GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi);
            spare(h, inside);
        }
        r
    }
}

/// A taskbar that hides itself needs a line of the screen left free, or it can't be called back.
unsafe fn spare(h: HWND, r: &mut RECT) {
    unsafe {
        let mut a = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, ..Default::default() };
        if SHAppBarMessage(ABM_GETSTATE, &mut a) as u32 & ABS_AUTOHIDE == 0 {
            return;
        }
        let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut m).as_bool() {
            return;
        }
        for edge in [ABE_LEFT, ABE_TOP, ABE_RIGHT, ABE_BOTTOM] {
            let mut a = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, uEdge: edge, rc: m.rcMonitor, ..Default::default() };
            if SHAppBarMessage(ABM_GETAUTOHIDEBAREX, &mut a) == 0 {
                continue;
            }
            match edge {
                ABE_LEFT => r.left = r.left.max(m.rcMonitor.left + 2),
                ABE_TOP => r.top = r.top.max(m.rcMonitor.top + 2),
                ABE_RIGHT => r.right = r.right.min(m.rcMonitor.right - 2),
                _ => r.bottom = r.bottom.min(m.rcMonitor.bottom - 2),
            }
        }
    }
}
