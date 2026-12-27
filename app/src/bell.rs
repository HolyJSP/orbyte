//! Wakes the drawing thread the moment there's something to draw, so it neither waits for a
//! timer nor keeps looking when nothing has changed.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicI64, Ordering::Relaxed};
use std::time::Duration;
use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows::Win32::System::Threading::*;

struct Event(HANDLE);
unsafe impl Send for Event {} // an event handle may be used from any thread
unsafe impl Sync for Event {}
static BELLS: OnceLock<Option<[Event; 2]>> = OnceLock::new();
fn bells() -> Option<&'static [Event; 2]> {
    // They reset themselves when a wait ends, and remember a ring that came early.
    BELLS.get_or_init(|| unsafe { Some([Event(CreateEventW(None, false, false, None).ok()?), Event(CreateEventW(None, false, false, None).ok()?)]) }).as_ref()
}

/// A new picture from a screen, camera, page or video.
pub fn picture() {
    if let Some(b) = bells() {
        let _ = unsafe { SetEvent(b[1].0) };
    }
}
/// The scene, layout or something else you did changed.
pub fn changed() {
    if let Some(b) = bells() {
        let _ = unsafe { SetEvent(b[0].0) };
    }
}

/// When Windows made the newest screen picture that hasn't been shown yet, on the clock below. 0 is none.
pub static TAKEN: AtomicI64 = AtomicI64::new(0);
/// Windows' own clock, in 100 nanosecond steps. Captured pictures are stamped with it.
pub fn clock() -> i64 {
    let (mut c, mut f) = (0, 1);
    unsafe {
        let _ = QueryPerformanceCounter(&mut c);
        let _ = QueryPerformanceFrequency(&mut f);
    }
    (c as i128 * 10_000_000 / f.max(1) as i128) as i64
}
/// How long the newest screen picture took to get here, in microseconds.
pub fn lag() -> Option<u64> {
    let t = TAKEN.swap(0, Relaxed);
    (t > 0).then(|| (clock() - t) / 10).filter(|us| (0..1_000_000).contains(us)).map(|us| us as u64)
}

pub struct Waiter(Option<HANDLE>);
impl Waiter {
    pub fn new() -> Waiter {
        unsafe { Waiter(CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0).ok()) }
    }
    /// Wait this long, or until something changes, or (with `pictures`) until a new picture arrives.
    pub fn wait(&self, us: u64, pictures: bool) {
        let Some(b) = bells() else { return std::thread::sleep(Duration::from_micros(us)) };
        let all = [b[0].0, b[1].0];
        unsafe {
            if let Some(t) = self.0 {
                if SetWaitableTimer(t, &-(us as i64 * 10), 0, None, None, false).is_ok() {
                    let l = [all[0], t, all[1]];
                    if WaitForMultipleObjects(&l[..if pictures { 3 } else { 2 }], false, 1000).0 < WAIT_OBJECT_0.0 + 3 {
                        return;
                    }
                }
            }
            // Older Windows has no exact timer.
            WaitForMultipleObjects(&all[..if pictures { 2 } else { 1 }], false, us.div_ceil(1000).min(1000) as u32);
        }
    }
}
impl Drop for Waiter {
    fn drop(&mut self) {
        if let Some(t) = self.0 {
            let _ = unsafe { windows::Win32::Foundation::CloseHandle(t) };
        }
    }
}
