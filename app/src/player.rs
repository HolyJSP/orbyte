//! Plays video files: instant replays over the whole picture, and video sources in scenes.
use crate::capture::{Mgr, Shot, picture_type, reader_settings, show};
use crate::gpu::{Gpu, Pic};
use orbyte_core::Logger;
use orbyte_core::mixer::{Feed, To48};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::core::{GUID, HSTRING, Result};

/// Sound of every video that's playing, for the "Video files" channel in the mixer.
static SOUNDS: Mutex<Vec<Weak<Mutex<Feed>>>> = Mutex::new(vec![]);
/// Add everything that's playing into `out`.
pub fn pull_sound(out: &mut [f32]) {
    let mut one = vec![0.0; out.len()];
    SOUNDS.lock().unwrap().retain(|w| {
        let Some(f) = w.upgrade() else { return false };
        one.fill(0.0);
        f.lock().unwrap().pull(&mut one);
        out.iter_mut().zip(&one).for_each(|(o, x)| *o += x);
        true
    });
}

/// When the current run through the file started, and which run it is. The picture sets it and the
/// sound follows, so they stay together however long a video loops.
type Clock = Arc<Mutex<Option<(Instant, u64)>>>;

pub struct Player {
    shot: Arc<Mutex<Option<Shot>>>,
    done: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    pub error: Arc<Mutex<Option<String>>>,
    tex: Option<(ID3D11Texture2D, Pic)>,
}

impl Player {
    /// `speed` 0.5 is half speed. Sound only makes sense at normal speed.
    pub fn new(file: &Path, speed: f64, repeat: bool, sound: bool, g: &Gpu, log: Logger) -> Player {
        let p = Player { shot: Default::default(), done: Default::default(), stop: Default::default(), error: Default::default(), tex: None };
        let clock = Clock::default();
        let f = HSTRING::from(file.as_os_str());
        if sound {
            let (f, stop, clock) = (f.clone(), p.stop.clone(), clock.clone());
            std::thread::spawn(move || {
                com();
                let feed = Arc::new(Mutex::new(Feed::default()));
                SOUNDS.lock().unwrap().push(Arc::downgrade(&feed));
                let _ = play_sound(&f, &feed, &clock, &stop); // many videos have no sound
            });
        }
        let (shot, done, stop, error) = (p.shot.clone(), p.done.clone(), p.stop.clone(), p.error.clone());
        let mgr = Mgr(g.mgr.clone());
        std::thread::spawn(move || {
            let mgr = mgr;
            com();
            let speed = speed.clamp(0.1, 2.0);
            let go = |m| play(&f, speed, repeat, m, &shot, &clock, &stop);
            if let Err(e) = go(mgr.0.as_ref()).or_else(|_| go(None)) {
                log(format!("Video file: {e:?}"));
                *error.lock().unwrap() = Some("This video can't be played. Try an MP4 with H.264 video.".into());
            }
            done.store(true, Relaxed);
            crate::bell::picture();
        });
        p
    }
    /// The current picture, or None before it starts. `Err` once it's over.
    pub fn poll(&mut self, g: &Gpu) -> std::result::Result<Option<Pic>, ()> {
        let p = show(&self.shot, &mut self.tex, g);
        if self.done.load(Relaxed) { Err(()) } else { Ok(p) }
    }
}
impl Drop for Player {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
    }
}

fn com() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}
fn rewind(r: &IMFSourceReader) -> Result<()> {
    unsafe { r.SetCurrentPosition(&GUID::zeroed(), &PROPVARIANT::from(0i64)) }
}
const ENDED: u32 = MF_SOURCE_READERF_ENDOFSTREAM.0 as u32;
const BROKE: u32 = MF_SOURCE_READERF_ERROR.0 as u32;

fn play(file: &HSTRING, speed: f64, repeat: bool, mgr: Option<&IMFDXGIDeviceManager>, shot: &Mutex<Option<Shot>>, clock: &Clock, stop: &AtomicBool) -> Result<()> {
    unsafe {
        let r = MFCreateSourceReaderFromURL(file, &reader_settings(mgr)?)?;
        let video = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
        r.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false)?;
        r.SetStreamSelection(video, true)?;
        r.SetCurrentMediaType(video, None, &picture_type(mgr.is_some())?)?;
        let (mut start, mut run): (Option<(Instant, i64)>, u64) = (None, 0);
        while !stop.load(Relaxed) {
            let (mut flags, mut ts, mut s) = (0, 0, None);
            r.ReadSample(video, 0, None, Some(&mut flags), Some(&mut ts), Some(&mut s))?;
            if flags & BROKE != 0 || flags & ENDED != 0 && (!repeat || start.is_none()) {
                return Ok(());
            }
            if flags & ENDED != 0 {
                rewind(&r)?;
                (start, run) = (None, run + 1);
                continue;
            }
            let Some(s) = s else { continue };
            let t = r.GetCurrentMediaType(video)?;
            let size = t.GetUINT64(&MF_MT_FRAME_SIZE)?;
            let (w, h) = ((size >> 32) as u32, size as u32);
            let stride = t.GetUINT32(&MF_MT_DEFAULT_STRIDE).map(|v| v as i32).unwrap_or(w as i32 * 4);
            let (t0, first) = *start.get_or_insert_with(|| {
                *clock.lock().unwrap() = Some((Instant::now(), run));
                (Instant::now(), ts)
            });
            let due = t0 + Duration::from_secs_f64((ts - first).max(0) as f64 / 1e7 / speed);
            let now = Instant::now();
            if now > due + Duration::from_millis(80) {
                continue; // this PC can't keep up: skip a frame rather than slow down
            }
            if let Some(x) = Shot::new(s, w, h, stride)? {
                std::thread::sleep(due.saturating_duration_since(Instant::now()));
                *shot.lock().unwrap() = Some(x);
                crate::bell::picture();
            }
        }
        Ok(())
    }
}

fn play_sound(file: &HSTRING, feed: &Mutex<Feed>, clock: &Clock, stop: &AtomicBool) -> Result<()> {
    unsafe {
        let r = MFCreateSourceReaderFromURL(file, None)?;
        let sound = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;
        r.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false)?;
        r.SetStreamSelection(sound, true)?;
        let t = MFCreateMediaType()?;
        t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
        t.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_Float)?;
        r.SetCurrentMediaType(sound, None, &t)?;
        let t = r.GetCurrentMediaType(sound)?;
        let (rate, ch) = (t.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND)?, t.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS)?);
        let mut run = 0;
        let now = |stop: &AtomicBool| loop {
            match *clock.lock().unwrap() {
                Some(c) => break Some(c),
                None if stop.load(Relaxed) => break None,
                None => {}
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        loop {
            let mut conv = To48::new(rate, ch);
            // One run through the file.
            loop {
                let Some((t0, at)) = now(stop) else { return Ok(()) };
                if at != run {
                    run = at;
                    break; // the picture started again
                }
                let (mut flags, mut ts, mut s) = (0, 0, None);
                r.ReadSample(sound, 0, None, Some(&mut flags), Some(&mut ts), Some(&mut s))?;
                if flags & BROKE != 0 {
                    return Ok(());
                }
                if flags & ENDED != 0 {
                    while !stop.load(Relaxed) && clock.lock().unwrap().is_some_and(|c| c.1 == run) {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    if stop.load(Relaxed) {
                        return Ok(());
                    }
                    run = clock.lock().unwrap().map_or(0, |c| c.1);
                    break;
                }
                let Some(s) = s else { continue };
                // The mixer holds 40 ms itself, so hand sound over a little early.
                let due = t0 + Duration::from_nanos(ts.max(0) as u64 * 100);
                while !stop.load(Relaxed) && due > Instant::now() + Duration::from_millis(50) {
                    std::thread::sleep((due - Instant::now()).saturating_sub(Duration::from_millis(50)).min(Duration::from_millis(100)));
                }
                if stop.load(Relaxed) {
                    return Ok(());
                }
                let b = s.ConvertToContiguousBuffer()?;
                let (mut p, mut n) = (std::ptr::null_mut(), 0);
                b.Lock(&mut p, None, Some(&mut n))?;
                let pcm = conv.push(std::slice::from_raw_parts(p as *const f32, n as usize / 4));
                b.Unlock()?;
                feed.lock().unwrap().push(&pcm);
            }
            rewind(&r)?;
        }
    }
}
