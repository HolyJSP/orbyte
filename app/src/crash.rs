//! When something breaks badly, write down where. Without this, a crash inside a graphics driver or
//! Windows itself closes Orbyte and leaves nothing to go on.
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use windows::Win32::Foundation::HMODULE;
use windows::Win32::System::Diagnostics::Debug::{EXCEPTION_POINTERS, RtlCaptureStackBackTrace, SetUnhandledExceptionFilter};
use windows::Win32::System::LibraryLoader::{GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, GetModuleFileNameW, GetModuleHandleExW};

/// "nvwgf2umx.dll+1a2b3c": which file, and how far into it.
fn place(at: usize) -> String {
    let (mut m, mut b) = (HMODULE::default(), [0u16; 300]);
    let n = unsafe {
        let _ = GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, windows::core::PCWSTR(at as _), &mut m);
        if m.is_invalid() { 0 } else { GetModuleFileNameW(Some(m), &mut b) }
    };
    let p = String::from_utf16_lossy(&b[..n as usize]);
    // Only the file's name: the folder can have your name in it.
    if p.is_empty() { format!("{at:x}") } else { format!("{}+{:x}", p.rsplit('\\').next().unwrap_or(""), at - m.0 as usize) }
}
/// The calls that led here, newest first.
fn trail() -> String {
    let mut a = [std::ptr::null_mut(); 40];
    let n = unsafe { RtlCaptureStackBackTrace(1, &mut a, None) } as usize;
    a[..n].iter().map(|p| place(*p as usize)).collect::<Vec<_>>().join(" ")
}
fn thread() -> String {
    std::thread::current().name().unwrap_or("Windows").to_string()
}

unsafe extern "system" fn fault(p: *const EXCEPTION_POINTERS) -> i32 {
    static ONCE: AtomicBool = AtomicBool::new(false);
    if !ONCE.swap(true, Relaxed) && !p.is_null() {
        if let Some(r) = unsafe { (*p).ExceptionRecord.as_ref() } {
            // Its own handle: whoever crashed may be holding the ordinary log.
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(crate::app::folder().join("orbyte.log")) {
                let _ = writeln!(f, "CRASH {:08x} in {} ({})", r.ExceptionCode.0, place(r.ExceptionAddress as usize), thread());
                let _ = writeln!(f, "CRASH calls: {}", trail());
            }
        }
    }
    0 // carry on as usual: Windows makes its own report and starts Orbyte again
}

pub fn watch(log: orbyte_core::Logger) {
    std::panic::set_hook(Box::new(move |p| {
        log(format!("CRASH {} ({})", p.to_string().replace('\n', " "), thread()));
        log(format!("CRASH calls: {}", trail()));
    }));
    unsafe { SetUnhandledExceptionFilter(Some(fault)) };
}

/// What the last run wrote down before it stopped, for the report. Read this before logging a new start.
pub fn last() -> String {
    let d = std::fs::read(crate::app::folder().join("orbyte.log")).unwrap_or_default();
    let t = String::from_utf8_lossy(&d[d.len().saturating_sub(60_000)..]).into_owned();
    orbyte_core::cover::crash_lines(&t)
}
