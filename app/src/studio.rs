//! The engine room: one thread draws and encodes, one mixes sound, and both feed `Track`s.
use crate::audio::Capture;
use crate::capture::{Camera, ScreenCapture, winrt_device};
use crate::encoder::{Encoder, Settings, can_make};
use crate::gpu::{Gpu, Layout, Pic, Preview, Target};
use crate::player::Player;
use crate::tracks::{AUDIO_KBPS, LiveTrack, RecTrack, Shape, Track};
use orbyte_core::Logger;
use orbyte_core::aac::{Aac, Bank};
use orbyte_core::codec::Codec;
use orbyte_core::config::Destination;
use orbyte_core::lean::Meters;
use orbyte_core::live::{Live, REWIND_MS};
use orbyte_core::mixer::{Mixer, PRIME};
use orbyte_core::state::{Output, Plan, State, Video, is_page};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};
use tokio::runtime::Runtime;
use tokio::sync::oneshot::Receiver as Receive;
use windows::Win32::Foundation::HWND;
use windows::Win32::Media::MediaFoundation::{MF_VERSION, MFSTARTUP_FULL, MFStartup};
use windows::Win32::Media::{timeBeginPeriod, timeEndPeriod};
use windows::Win32::System::Threading::AvSetMmThreadCharacteristicsW;
use windows::core::HSTRING;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};

pub enum VideoMsg {
    Size(u32, u32),
    Layout(Layout),
    /// A drawn picture (text or an image file) for a source: width, height, BGRA.
    Image(String, u32, u32, Vec<u8>),
    /// Stinger pictures, 30 a second. Replaces the old ones.
    Sting(Vec<(u32, u32, Vec<u8>)>),
    /// Play a clip over each picture once (landscape, vertical), at this speed. None stops it.
    Replay(Option<([Option<PathBuf>; 2], f64)>),
}

/// Sends to the drawing thread and wakes it.
#[derive(Clone)]
pub struct ToVideo(Sender<VideoMsg>);
impl ToVideo {
    pub fn send(&self, m: VideoMsg) -> Result<(), std::sync::mpsc::SendError<VideoMsg>> {
        self.0.send(m)?;
        crate::bell::changed();
        Ok(())
    }
}

pub const STING_FPS: u64 = 30;
/// How much sooner than its limit the preview may show a picture, in microseconds.
const EARLY: u64 = 3_000;

struct Change {
    old: String,
    t0: u64,
    us: u64,
    how: String,
}

pub struct Shared {
    pub state: RwLock<Arc<State>>,
    pub tracks: [Mutex<Track>; 2],
    /// Streams that were ended but still have delayed video to send.
    pub draining: Mutex<Vec<Arc<Live>>>,
    epoch: Instant,
    pub emit: Box<dyn Fn(Value) + Send + Sync>,
    pub log: Logger,
    pub asc: Vec<u8>,
    /// Percent of the chosen bitrate to use, per picture. Lowered when the upload struggles.
    pub rate: [AtomicU32; 2],
    pub missed: AtomicU64,
    /// A game or another window hides Orbyte completely, so nothing on screen needs drawing.
    pub hidden: AtomicBool,
    /// The window is only a small bar.
    pub mini: AtomicBool,
    /// Asked to hide or show the game by hand, and whether it's hidden now.
    pub veil_flip: AtomicBool,
    pub veil: AtomicBool,
    /// Another app is in front.
    pub away: AtomicBool,
    /// 0 to 2: how far to step back because the graphics card is full.
    pub ease: AtomicU8,
    /// What the sound meters show, for the engine to draw. The number goes up when they move.
    pub meters: Mutex<Meters>,
    pub moved: AtomicU64,
    /// The page draws them itself.
    pub levels: AtomicBool,
    /// Longest and total time spent drawing since last read, in microseconds, and how many times.
    pub work: [AtomicU64; 3],
    /// How long a screen picture takes to reach the preview, in microseconds.
    pub lag: AtomicU64,
    pub drawn: AtomicU64,
    pub info: Mutex<Value>,
    pub problems: Mutex<HashMap<String, String>>,
    quit: AtomicBool,
}

impl Shared {
    fn us(&self) -> u64 {
        self.epoch.elapsed().as_micros() as u64
    }
    pub fn toast(&self, m: impl Into<String>) {
        (self.emit)(json!({ "t": "toast", "m": m.into() }));
    }
    pub fn problem(&self, id: &str, e: Option<String>) {
        let mut p = self.problems.lock().unwrap();
        match e {
            Some(e) => p.insert(id.into(), e),
            None => p.remove(id),
        };
    }
}

pub struct Studio {
    pub shared: Arc<Shared>,
    pub video: ToVideo,
    pub rt: Arc<Runtime>,
    threads: Vec<std::thread::JoinHandle<()>>,
}

pub fn output(s: &State, i: usize) -> &Output {
    if i == 0 { &s.out.l } else { &s.out.v }
}
fn shape(o: &Output) -> Shape {
    let (w, h) = o.size();
    Shape { w, h, fps: o.fps(), kbps: o.kbps() }
}

/// Prepare this thread and the process for media work.
pub fn media_start() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let _ = MFStartup(MF_VERSION, MFSTARTUP_FULL);
    }
}
/// Windows can count time in smaller steps, which keeps the whole PC a little more awake. Only ask while
/// something is being made.
fn exact_time(on: bool) {
    static ON: AtomicBool = AtomicBool::new(false);
    if ON.swap(on, Relaxed) != on {
        unsafe { if on { timeBeginPeriod(1) } else { timeEndPeriod(1) } };
    }
}
/// The most pixels high each camera is shown, in any scene and picture.
fn camera_size(st: &State, id: &str) -> u32 {
    let mut most = 0.0f32;
    for (i, vertical) in [(0, false), (1, true)] {
        let o = output(st, i);
        let (w, h) = o.size();
        for s in &st.scenes {
            for q in st.quads(&s.id, vertical).iter().filter(|q| q.target == id) {
                // Pictures fill their box, so a tall box needs more than its width says.
                let tall = (q.rect[3] * h as f32).max(q.rect[2] * w as f32 * 9.0 / 16.0);
                let kept = 1.0 - (q.look.crop[1] + q.look.crop[3]).max(q.look.crop[0] + q.look.crop[2]).clamp(0.0, 90.0) / 100.0;
                most = most.max(tall / kept);
            }
        }
    }
    most as u32
}

impl Studio {
    pub fn start(hwnd: isize, size: (u32, u32), emit: Box<dyn Fn(Value) + Send + Sync>, log: Logger) -> Result<Studio, String> {
        let asc = Aac::new(AUDIO_KBPS)?.asc;
        let shared = Arc::new(Shared {
            state: Default::default(),
            tracks: Default::default(),
            draining: Default::default(),
            epoch: Instant::now(),
            emit,
            log,
            asc,
            rate: [AtomicU32::new(100), AtomicU32::new(100)],
            missed: AtomicU64::new(0),
            hidden: AtomicBool::new(false),
            mini: AtomicBool::new(false),
            veil_flip: AtomicBool::new(false),
            veil: AtomicBool::new(false),
            away: AtomicBool::new(false),
            ease: AtomicU8::new(0),
            meters: Default::default(),
            moved: AtomicU64::new(0),
            levels: AtomicBool::new(true),
            work: Default::default(),
            lag: AtomicU64::new(0),
            drawn: AtomicU64::new(0),
            info: Mutex::new(json!({})),
            problems: Default::default(),
            quit: AtomicBool::new(false),
        });
        let rt = Arc::new(tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().map_err(|e| e.to_string())?);
        let (tx, rx) = channel();
        let (a, b) = (shared.clone(), shared.clone());
        let threads = vec![
            std::thread::Builder::new().name("video".into()).spawn(move || {
                media_start();
                // A driver update or crash takes the graphics card away for a moment: start drawing
                // again. Streams stay connected meanwhile.
                let (mut size, mut tries) = (size, 0);
                loop {
                    let t = Instant::now();
                    let Err(e) = video_loop(&a, &rx, hwnd, &mut size) else { return };
                    (a.log)(format!("Video stopped: {e:?}"));
                    tries = if t.elapsed() > Duration::from_secs(60) { 1 } else { tries + 1 };
                    if tries > 5 {
                        return a.toast(format!("The graphics card keeps having a problem: {}. Restart Orbyte.", e.message()));
                    }
                    std::thread::sleep(Duration::from_secs(tries));
                    (a.emit)(json!({ "t": "redraw" }));
                    a.toast("The graphics card restarted. Your video is back.");
                }
            }),
            std::thread::Builder::new().name("mixer".into()).spawn(move || {
                media_start();
                sound_loop(&b);
            }),
        ]
        .into_iter()
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
        Ok(Studio { shared, video: ToVideo(tx), rt, threads })
    }

    pub fn state(&self) -> Arc<State> {
        self.shared.state.read().unwrap().clone()
    }
    pub fn is_live(&self) -> bool {
        self.shared.tracks.iter().any(|t| t.lock().unwrap().live.is_some())
    }
    pub fn is_recording(&self) -> bool {
        self.shared.tracks.iter().any(|t| t.lock().unwrap().rec.is_some())
    }

    /// `to[0]` gets the landscape picture, `to[1]` the vertical one.
    pub fn go_live(&self, to: [Vec<Destination>; 2]) -> Result<(), String> {
        if self.is_live() {
            return Ok(());
        }
        let st = self.state();
        let mut any = false;
        for (i, d) in to.into_iter().enumerate() {
            if d.is_empty() || !output(&st, i).on {
                continue;
            }
            let plain = d.iter().any(|d| !d.modern);
            {
                let t = self.shared.tracks[i].lock().unwrap();
                if plain && t.codec != Codec::H264 && t.rec.is_some() {
                    return Err(format!("You're recording in {}, which one of your sites can't take. Stop the recording, or go live first and then record.", t.codec.name()));
                }
            }
            any = true;
            self.shared.rate[i].store(100, Relaxed);
            let live = Arc::new(Live::with(self.rt.handle(), d, if st.plug.delay { REWIND_MS } else { 0 }, self.shared.log.clone()));
            self.shared.tracks[i].lock().unwrap().live = Some(LiveTrack::new(live, plain));
        }
        if any { Ok(()) } else { Err("Nothing to stream. Add a stream key in Settings, Streaming, and keep an output on in Video.".into()) }
    }
    pub fn end_live(&self) {
        for t in &self.shared.tracks {
            if let Some(l) = t.lock().unwrap().live.take() {
                l.live.end();
                self.shared.draining.lock().unwrap().push(l.live);
            }
        }
    }
    pub fn delay(&self, secs: u64, style: &str) {
        for t in &self.shared.tracks {
            if let Some(l) = &t.lock().unwrap().live {
                l.live.set_delay(secs, style);
            }
        }
    }
    pub fn record(&self, base: PathBuf) -> Result<(), String> {
        let st = self.state();
        let both = st.out.l.on && st.out.v.on;
        if !st.out.l.on && !st.out.v.on {
            return Err("Both outputs are off. Turn one on in Settings, Video.".into());
        }
        for i in 0..2 {
            let o = output(&st, i);
            if !o.on {
                continue;
            }
            let p = if i == 1 && both { base.with_file_name(format!("{} vertical.mp4", base.file_stem().unwrap_or_default().to_string_lossy())) } else { base.clone() };
            let each = st.ch.iter().filter(|c| st.split && c.r.rec).map(|c| (c.id.clone(), c.name.clone())).collect();
            let r = RecTrack::new(p, shape(o), &self.shared.asc, each).map_err(|e| format!("Couldn't create the recording: {e}"))?;
            self.shared.tracks[i].lock().unwrap().rec = Some(r);
        }
        Ok(())
    }
    /// This moment: the recording and how many milliseconds in, and an answer that comes when viewers get to
    /// it. The landscape and vertical pictures run side by side, so the first one speaks for both.
    pub fn mark(&self) -> (Option<(PathBuf, u64)>, Option<Receive<Option<u64>>>) {
        let us = self.shared.us();
        let (mut rec, mut live) = (None, None);
        for t in &self.shared.tracks {
            let t = t.lock().unwrap();
            if let (None, Some(r)) = (&rec, t.rec.as_ref().filter(|r| r.error.is_none())) {
                rec = Some((r.path.clone(), r.at(us) / 1000));
            }
            if let (None, Some(l)) = (&live, &t.live) {
                live = Some(l.live.mark());
            }
        }
        (rec, live)
    }
    pub fn pause(&self, on: bool) {
        for t in &self.shared.tracks {
            if let Some(r) = &mut t.lock().unwrap().rec {
                r.pause(on);
            }
        }
    }
    /// Finish the files. Returns the first one's path.
    pub fn stop_recording(&self) -> Result<Option<PathBuf>, String> {
        let mut first = None;
        for t in &self.shared.tracks {
            let rec = t.lock().unwrap().rec.take();
            if let Some(mut r) = rec {
                let n = r.finish().map_err(|e| format!("The recording may be incomplete: {e}"))?;
                if let Some(e) = r.error {
                    return Err(format!("The recording stopped early: {e}"));
                }
                if n == 0 {
                    let _ = std::fs::remove_file(&r.path);
                } else {
                    first.get_or_insert(r.path);
                }
            }
        }
        Ok(first)
    }
    pub fn shutdown(&mut self) {
        let _ = self.stop_recording();
        self.end_live();
        let t = Instant::now(); // give the sites a moment to hear that the stream is over
        while t.elapsed() < Duration::from_secs(2) && self.shared.draining.lock().unwrap().iter().any(|l| !l.done()) {
            std::thread::sleep(Duration::from_millis(50));
        }
        self.shared.quit.store(true, Relaxed);
        for t in self.threads.drain(..) {
            let _ = t.join();
        }
    }
}

/// Save the last seconds of each picture. Returns the files (landscape, vertical).
pub fn clip(sh: &Shared, base: PathBuf, secs: u64) -> Result<[Option<PathBuf>; 2], String> {
    let rings = [0, 1].map(|i| {
        let t = sh.tracks[i].lock().unwrap();
        t.busy().then(|| (t.ring.clone(), t.size))
    });
    if rings.iter().all(|r| r.is_none()) {
        return Err("Clips work while you're live or recording. To have them ready all the time, turn that on in Settings, Clips.".into());
    }
    let _ = std::fs::create_dir_all(base.parent().unwrap_or(&base));
    let (both, mut out) = (rings.iter().all(|r| r.is_some()), [None, None]);
    for (i, r) in rings.into_iter().enumerate() {
        let Some((ring, size)) = r else { continue };
        let p = if i == 1 && both { base.with_file_name(format!("{} vertical.mp4", base.file_stem().unwrap_or_default().to_string_lossy())) } else { base.clone() };
        let f = std::fs::File::create(&p).map_err(|e| format!("Couldn't save the clip: {e}"))?;
        if let Err(e) = ring.save(std::io::BufWriter::new(f), size, &sh.asc, secs) {
            let _ = std::fs::remove_file(&p);
            return Err(format!("Couldn't save the clip: {e}"));
        }
        out[i] = Some(p);
    }
    Ok(out)
}

/// Tell Windows this thread has media deadlines, so a busy game can't starve it.
fn fast_thread(kind: &str) {
    let mut i = 0;
    let _ = unsafe { AvSetMmThreadCharacteristicsW(&HSTRING::from(kind), &mut i) };
}

struct Sources {
    screens: HashMap<String, ScreenCapture>,
    cams: HashMap<String, Camera>,
    /// By source id.
    webs: HashMap<String, ScreenCapture>,
    /// Video files, by source id, with the settings they were opened with. They play while shown.
    vids: HashMap<String, (Video, Player, bool)>,
    /// By target id for captures, by source id for the rest.
    pics: HashMap<String, Pic>,
}

struct Scenes {
    from: Option<Target>,
    to: Target,
    /// Only exists while something is drawn over the scene.
    mix: Option<Target>,
    /// The state of every picture when `to` was last drawn.
    drawn: u64,
}

fn video_loop(sh: &Arc<Shared>, rx: &Receiver<VideoMsg>, hwnd: isize, size: &mut (u32, u32)) -> windows::core::Result<()> {
    let g = Gpu::new()?;
    let dev = winrt_device(&g)?;
    {
        let mut i = sh.info.lock().unwrap();
        (i["gpu"], i["codecs"]) = (json!(g.name()), json!(can_make()));
    }
    let mut view = Preview::new(&g, HWND(hwnd as _), size.0, size.1)?;
    let mut at = Layout::default();
    let mut src = Sources { screens: HashMap::new(), cams: HashMap::new(), webs: HashMap::new(), vids: HashMap::new(), pics: HashMap::new() };
    let mut pics: [Option<Scenes>; 2] = [None, None];
    let mut edit: [Option<(Target, u64)>; 2] = [None, None]; // studio mode: the scene being got ready
    let mut enc: [Option<Encoder>; 2] = [None, None];
    let mut next = [0u64; 2];
    let mut asked = [0u64; 2];
    let mut only = false; // set when the graphics card refused HEVC or AV1
    let mut soft = false; // set when the graphics card's encoder failed mid-stream
    let mut scene = String::new();
    let mut change: Option<Change> = None;
    let mut sting: Vec<Pic> = vec![];
    let mut replay: [Option<Player>; 2] = [None, None];
    let mut replaying = false;
    let mut known: Arc<State> = Default::default();
    let mut tick = 0u64;
    let mut start = sh.us();
    let mut rate = 60;
    let (mut next_view, mut seen_at) = (0, (u64::MAX, 0u64)); // which pictures the preview last showed, and when
    let waiter = crate::bell::Waiter::new();
    let mut on_time = true; // this round is for the steady pace of the stream, not only for the preview
    let mut looked = 0;
    let mut cam: Option<crate::camera::Camera> = None;
    let mut last_cam = 0;
    let mut on_pages: Vec<String> = vec![];
    let mut bars = 0; // which move of the meters the preview last showed
    let mut whole = true; // the layout changed, so all of the window is new
    let mut plan = Plan::default();
    let mut checked = Instant::now();
    let mut veil = orbyte_core::veil::Veil::default();
    sh.veil.store(false, Relaxed);
    let mut veiled: Vec<(String, String)> = vec![];
    let (mut still, mut cover, mut game, mut game_seen) = (false, None::<(String, String)>, String::new(), Instant::now());
    fast_thread("Capture");

    while !sh.quit.load(Relaxed) {
        while let Ok(m) = rx.try_recv() {
            g.changed();
            match m {
                VideoMsg::Size(w, h) => *size = (w, h),
                VideoMsg::Replay(r) => {
                    replay = match r {
                        Some((files, speed)) => files.map(|f| f.map(|f| Player::new(&f, speed, false, false, &g, sh.log.clone()))),
                        None => [None, None],
                    }
                }
                VideoMsg::Layout(l) => {
                    sh.levels.store(l.levels || l.meters.is_empty(), Relaxed);
                    (at, whole) = (l, true);
                }
                VideoMsg::Sting(f) => sting = f.iter().filter_map(|(w, h, d)| g.texture(*w, *h, 8, Some(d)).and_then(|t| g.pic(&t, *w, *h, false)).ok()).collect(),
                VideoMsg::Image(id, w, h, d) => {
                    let p = g.texture(w, h, 8 /* shader resource */, Some(&d)).and_then(|t| g.pic(&t, w, h, false));
                    if let Ok(p) = p {
                        src.pics.insert(id, p);
                    }
                }
            }
        }
        // The graphics card can be taken away while nothing is being shown, for example when a game crashes it.
        if checked.elapsed() > Duration::from_secs(1) {
            checked = Instant::now();
            unsafe { g.dev.GetDeviceRemovedReason() }?;
        }
        let st = sh.state.read().unwrap().clone();
        let now = sh.us();
        let news = !Arc::ptr_eq(&st, &known);
        if news {
            g.sharp.store(st.effort != "light", Relaxed);
            if st.direct && !known.direct {
                crate::encoder::forgive(); // switched back on, so it gets another try
            }
            sync_sources(&mut src, &st, sh, &g);
            veiled = st.veiled();
            if !st.same_but_sound(&known) {
                g.changed();
            }
            known = st.clone();
        }

        // Steam's overlay opens in the game: hold on to its last picture, before a new one is looked at.
        let flip = sh.veil_flip.swap(false, Relaxed);
        if flip && veiled.is_empty() {
            sh.toast("Turn on Hide Steam overlay in your game's Source settings first");
        }
        let was = still;
        still = !veiled.is_empty() && {
            let (keys, esc, pointer) = crate::capture::keys();
            // Asking which program is in front costs a little, so only when it matters.
            let front = if keys || still { crate::capture::playing(veiled.iter().map(|v| v.0.as_str())) } else { None };
            if game_seen.elapsed() > Duration::from_secs(1) {
                game_seen = Instant::now();
                if still && !game.is_empty() && !crate::capture::running(&game) {
                    game.clear();
                    veil.look(orbyte_core::veil::Look { gone: true, ..Default::default() }, now / 1000);
                }
            }
            let on = veil.look(orbyte_core::veil::Look { front: front.is_some(), keys, esc, pointer, flip, gone: false }, now / 1000);
            if on && !was {
                game = front.unwrap_or_default();
            }
            on
        };
        if veiled.is_empty() {
            veil = Default::default();
        }
        if still != was {
            g.changed();
            sh.veil.store(still, Relaxed);
            (sh.emit)(json!({ "t": "veil", "on": still }));
            // Another scene meanwhile, if the game on screen asks for one.
            let here = st.scenes.iter().find(|s| s.id == st.scene);
            let to = veiled.iter().find(|v| !v.1.is_empty() && v.1 != st.scene && plan.targets.contains(&v.0));
            cover = to.filter(|_| still && here.is_some()).map(|v| (st.scene.clone(), v.1.clone()));
        }
        // Going to a scene yourself comes first.
        if cover.as_ref().is_some_and(|c| c.0 != st.scene || !st.scenes.iter().any(|s| s.id == c.1)) {
            cover = None;
        }
        let want = cover.as_ref().map_or(&st.scene, |c| &c.1);
        {
            if *want != scene {
                let old = std::mem::take(&mut scene);
                let how = if st.trans == "sting" && sting.is_empty() { "fade" } else { &st.trans };
                let us = if how == "sting" { sting.len() as u64 * 1_000_000 / STING_FPS } else { (st.trans_ms.clamp(100.0, 3000.0) * 1000.0) as u64 };
                change = (how != "cut" && st.scenes.iter().any(|s| s.id == old)).then(|| Change { old, t0: now, us, how: how.into() });
                scene = want.clone();
            }
        }
        if change.as_ref().is_some_and(|c| now - c.t0 >= c.us) {
            change = None;
            g.changed();
        }

        // Covered, and nothing is being streamed, recorded or shown anywhere: let the sources rest.
        let making = st.keep || st.vcam.on || (0..2).any(|i| sh.tracks[i].lock().unwrap().busy());
        exact_time(making);
        let idle = !making && (sh.mini.load(Relaxed) || st.eco && sh.hidden.load(Relaxed));
        // While you do something else, only the preview needs pictures, and that's slower.
        let pictures = if making || !sh.away.load(Relaxed) { (0..2).filter(|i| output(&st, *i).on).map(|i| output(&st, i).fps()).max().unwrap_or(60) } else { st.pfps.clamp(5, 60) as u32 };
        crate::capture::FPS.store(pictures, Relaxed);
        crate::capture::COPY.store(st.plain, Relaxed);

        // Newest picture from everything on screen.
        let shows: Vec<&str> = std::iter::once(&scene).chain(change.as_ref().map(|c| &c.old)).chain(st.studio.on.then_some(&st.studio.scene)).map(|s| s.as_str()).collect();
        if news || !plan.is_for(&shows) {
            plan = Plan::new(&st, &shows);
        }
        // While streaming, a round for the preview may have looked a moment ago. Don't copy it all twice.
        let look = !idle && (!on_time || now - looked > 5_000 || enc.iter().all(|e| e.is_none()));
        if look {
            looked = now;
        }
        // Something solid can cover a source completely, like a game in front of the whole screen. Nobody sees it, so
        // it isn't captured or drawn. Going by the pictures there are, it's back as soon as the cover goes.
        let mut under: HashSet<&str> = HashSet::new();
        let mut above: HashSet<&str> = HashSet::new();
        for q in shows.iter().flat_map(|s| [plan.quads(s, false), plan.quads(s, true)]) {
            for (q, b) in q.iter().zip(orbyte_core::lean::buried(q, |q| crate::gpu::solid(q, &src.pics))) {
                let id = if q.target.is_empty() { &q.source } else { &q.target };
                if b { under.insert(id) } else { above.insert(id) };
            }
        }
        under.retain(|id| !above.contains(id));
        for id in plan.targets.iter().filter(|id| look && !under.contains(id.as_str())) {
            if still && veiled.iter().any(|v| v.0 == *id) {
                continue; // its last picture stays
            }
            let p = if let Some(c) = src.screens.get_mut(id) {
                let p = c.poll(&g, &dev);
                sh.problem(id, c.error.clone());
                p
            } else if let Some(c) = src.cams.get_mut(id) {
                let p = c.poll(&g);
                sh.problem(id, c.error.lock().unwrap().clone());
                p
            } else {
                None
            };
            match p {
                Some(p) => src.pics.insert(id.clone(), p),
                None => src.pics.remove(id).inspect(|_| g.changed()),
            };
        }
        src.screens.iter_mut().filter(|(id, _)| idle || under.contains(id.as_str()) || !plan.targets.contains(id)).for_each(|(_, c)| c.rest());
        let pages: Vec<String> = if idle { vec![] } else { plan.pages.iter().filter(|p| !under.contains(p.as_str())).cloned().collect() };
        src.webs.iter_mut().filter(|(id, _)| !pages.contains(id)).for_each(|(_, c)| c.rest());
        if pages != on_pages {
            on_pages.clone_from(&pages);
            crate::web::show(on_pages.clone());
        }
        for id in &pages {
            if let Some(p) = src.webs.get_mut(id).and_then(|c| c.poll(&g, &dev)) {
                src.pics.insert(id.clone(), p);
            }
        }
        src.vids.retain(|id, _| plan.videos.iter().any(|v| v.0 == *id));
        for (id, v) in &plan.videos {
            let Some(v) = v else { continue };
            if src.vids.get(id).is_none_or(|x| x.0 != *v) {
                let p = Player::new(std::path::Path::new(&v.path), 1.0, v.repeat, v.sound, &g, sh.log.clone());
                src.vids.insert(id.clone(), (v.clone(), p, false));
            }
            let (v, p, over) = src.vids.get_mut(id).unwrap();
            sh.problem(id, p.error.lock().unwrap().clone());
            match p.poll(&g) {
                Ok(Some(pic)) => drop(src.pics.insert(id.clone(), pic)),
                Ok(None) => {}
                Err(()) => {
                    if v.end == "hide" && src.pics.remove(id).is_some() {
                        g.changed();
                    }
                    if !std::mem::replace(over, true) {
                        (sh.emit)(json!({ "t": "video_end", "id": id }));
                    }
                }
            }
        }
        let mut shown = [None, None];
        for i in 0..2 {
            match replay[i].as_mut().map(|p| p.poll(&g)) {
                Some(Ok(p)) => shown[i] = p,
                Some(Err(())) => replay[i] = None,
                None => {}
            }
        }
        let on = replay.iter().any(|r| r.is_some());
        if on != replaying {
            replaying = on;
            g.changed();
            (sh.emit)(json!({ "t": "replaying", "on": on }));
        }

        if !st.vcam.on {
            cam = None;
        } else {
            let (w, h) = if st.vcam.big { (1920, 1080) } else { (1280, 720) };
            if cam.as_ref().is_none_or(|c| c.size != (w, h)) {
                cam = Some(crate::camera::Camera::new(&g, w, h)?);
            }
        }
        let hidden = st.eco && sh.hidden.load(Relaxed);
        let fresh = g.stamp.load(Relaxed); // read before drawing, so a picture that lands midway isn't missed
        // Draw each output picture and hand it to its encoder.
        for i in 0..2 {
            let o = output(&st, i);
            let (busy, hungry, codec) = {
                let mut t = sh.tracks[i].lock().unwrap();
                t.keep = st.keep && o.on;
                t.ring.keep = st.hold();
                let want = if only || soft || st.enc == "cpu" || t.plain() { Codec::H264 } else { Codec::named(&st.codec) };
                if let Some(_) = enc[i].as_ref().filter(|e| e.set.codec != want) {
                    if t.settled() { enc[i] = None }
                }
                (t.busy(), t.hungry(), want)
            };
            let seen = !hidden && if i == 0 { at.l[2] > 0.0 || at.pl[2] > 0.0 } else { at.v[2] > 0.0 || at.pv[2] > 0.0 } || i == 0 && cam.is_some();
            if !busy && enc[i].is_some() {
                enc[i] = None;
            }
            // Size and quality are fixed while live or recording.
            let sp = match &enc[i] {
                Some(e) => Shape { w: e.set.w, h: e.set.h, fps: e.set.fps, kbps: e.set.kbps },
                None => shape(o),
            };
            if !busy && !seen {
                (pics[i], edit[i]) = (None, None);
                continue;
            }
            if pics[i].as_ref().is_none_or(|p| (p.to.pic.w, p.to.pic.h) != (sp.w, sp.h)) {
                pics[i] = Some(Scenes { from: None, to: g.target(sp.w, sp.h)?, mix: None, drawn: 0 });
            }
            let p = pics[i].as_mut().unwrap();
            // A still scene (or a 30 fps game at 60 fps) isn't drawn twice.
            let stamp = g.stamp.load(Relaxed);
            if p.drawn != stamp {
                g.scene(&p.to, plan.quads(&scene, i == 1), &src.pics);
                p.drawn = stamp;
            }
            if shown[i].is_none() && change.is_none() {
                (p.mix, p.from) = (None, None); // gives back 16 MB at 1080p, 66 MB at 4K
            } else if p.mix.is_none() {
                p.mix = Some(g.target(sp.w, sp.h)?);
            }
            let mut done = &p.to;
            if let (Some(r), Some(mix)) = (&shown[i], &p.mix) {
                g.sting(mix, &p.to.pic, r); // a replay covers the scene
                done = mix;
            } else if let Some(c) = &change {
                if p.from.is_none() {
                    p.from = Some(g.target(sp.w, sp.h)?);
                }
                let f = p.from.as_ref().unwrap();
                g.scene(f, plan.quads(&c.old, i == 1), &src.pics);
                let t = ((now - c.t0) as f32 / c.us as f32).clamp(0.0, 1.0);
                let mix = p.mix.as_ref().unwrap();
                let over = sting.get(((now - c.t0) * STING_FPS / 1_000_000) as usize).or(sting.last());
                match over {
                    Some(o) if c.how == "sting" => g.sting(mix, if t * 100.0 < st.sting.cut as f32 { &f.pic } else { &p.to.pic }, o),
                    _ => g.blend(mix, &f.pic, &p.to.pic, if c.how == "black" { t } else { 1.0 - (1.0 - t).powi(3) }, &c.how),
                }
                done = mix;
            }
            let mine = if i == 0 { at.l } else { at.v };
            if !st.studio.on || hidden || mine[2] <= 0.0 {
                edit[i] = None;
            } else {
                if edit[i].as_ref().is_none_or(|e| (e.0.pic.w, e.0.pic.h) != (sp.w, sp.h)) {
                    edit[i] = Some((g.target(sp.w, sp.h)?, 0));
                }
                let e = edit[i].as_mut().unwrap();
                if e.1 != stamp {
                    g.scene(&e.0, plan.quads(&st.studio.scene, i == 1), &src.pics);
                    e.1 = stamp;
                }
            }
            if let (0, Some(c)) = (i, &mut cam) {
                if now - last_cam + 3_000 >= 33_333 {
                    last_cam = now;
                    if let Err(e) = c.push(&g, &done.pic) {
                        (sh.log)(format!("Virtual camera: {e:?}"));
                    }
                }
            }
            if !busy {
                continue;
            }
            if enc[i].as_ref().is_some_and(|e| e.failed()) {
                if enc[i].as_ref().unwrap().give_up() {
                    sh.toast("Direct encoding stopped, so Orbyte is using the graphics card through Windows");
                } else {
                    soft = true;
                    sh.toast("The graphics card encoder stopped, so Orbyte switched to the processor");
                }
                enc[i] = None;
            }
            if enc[i].is_none() {
                let set = Settings { w: sp.w, h: sp.h, fps: sp.fps, kbps: sp.kbps, hardware: st.enc != "cpu" && !soft, direct: st.direct, codec, key_secs: st.kf.clamp(1, 4), bframes: if st.bframes && st.enc != "cpu" && !soft && codec != Codec::Av1 { 2 } else { 0 }, effort: match st.effort.as_str() { "light" => Some(20), "best" => Some(80), _ => None } };
                let s2 = sh.clone();
                let out = Box::new(move |us, f| s2.tracks[i].lock().unwrap().video(us, &f, codec, sp, &s2.asc));
                sh.tracks[i].lock().unwrap().codec = codec;
                match Encoder::new(&g, set, out, sh.log.clone()) {
                    Ok(e) => {
                        (sh.log)(format!("{}: {} at {}x{} {} fps", if i == 0 { "Landscape" } else { "Vertical" }, e.name, sp.w, sp.h, sp.fps));
                        sh.info.lock().unwrap()["encoder"] = json!(format!("{} ({})", e.name, codec.name()));
                        next[i] = now;
                        enc[i] = Some(e);
                    }
                    Err(e) if codec != Codec::H264 => {
                        (sh.log)(format!("{}: {e:?}", codec.name()));
                        only = true;
                        sh.toast(format!("Your graphics card can't make {}, so Orbyte is using H.264", codec.name()));
                        continue;
                    }
                    Err(e) => {
                        (sh.log)(format!("No encoder: {e:?}"));
                        *sh.tracks[i].lock().unwrap() = Track::default();
                        (sh.emit)(json!({ "t": "failed", "m": format!("Couldn't start making video: {}. Try a lower resolution.", e.message()) }));
                        continue;
                    }
                }
            }
            let e = enc[i].as_ref().unwrap();
            e.set_rate(if st.adapt { e.set.kbps * sh.rate[i].load(Relaxed) / 100 } else { e.set.kbps });
            if hungry && now - asked[i] > 250_000 {
                asked[i] = now;
                e.key(); // start a new stream or recording now, not at the next regular keyframe
            }
            let step = 1_000_000 / sp.fps as u64;
            if on_time && now + step / 4 >= next[i] {
                if let Err(x) = e.frame(&g, done, now) {
                    (sh.log)(format!("Frame lost: {x:?}"));
                    sh.missed.fetch_add(1, Relaxed);
                }
                sh.missed.fetch_add(e.skipped.swap(0, Relaxed) as u64, Relaxed);
                next[i] = (next[i] + step).max(now.saturating_sub(step));
            }
        }
        if on_time {
            sh.drawn.fetch_add(1, Relaxed);
        }

        // The preview: as soon as there's something new, up to 60 a second while you're here, fewer
        // while you play, none when it's covered.
        let nothing = [at.l, at.v, at.pl, at.pv].iter().all(|r| r[2] <= 0.0); // the preview is hidden: only the background is left to paint
        let away = sh.away.load(Relaxed);
        let easy = sh.ease.load(Relaxed);
        let every = if easy == 2 { 500_000 } else if nothing || easy == 1 { 100_000 } else if away { 1_000_000 / st.pfps.clamp(5, 60) as u64 } else { 16_667 };
        // A still preview isn't drawn again and again: once a second is only there to be safe.
        let bar = sh.moved.load(Relaxed);
        let still = seen_at.0 == fresh && change.is_none() && !replaying;
        let same = still && bar == bars && !whole && now - seen_at.1 < 1_000_000;
        if !hidden && !same && now + EARLY >= next_view {
            // Pictures come a little early or late. That mustn't cost one, or add up to more than the limit.
            next_view = (next_view + every).max(now + every / 4);
            // Everything again once a second, only to be safe.
            let only = (!whole && !st.plain && now - seen_at.1 < 1_000_000).then_some((!still, bar != bars));
            seen_at = (fresh, if only.is_some() { seen_at.1 } else { now });
            (bars, whole) = (bar, false);
            let pick = |i: usize| pics[i].as_ref().map(|p| p.mix.as_ref().unwrap_or(&p.to).pic.clone());
            let (l, v) = (pick(0), pick(1));
            let made = |i: usize| edit[i].as_ref().map(|e| &e.0.pic);
            let show = if st.studio.on { vec![(at.l, made(0)), (at.v, made(1)), (at.pl, l.as_ref()), (at.pv, v.as_ref())] } else { vec![(at.l, l.as_ref()), (at.v, v.as_ref())] };
            let meters = sh.meters.lock().unwrap();
            let drawn = view.draw(&g, *size, &at, &show, &|id| meters.get(id), only);
            drop(meters);
            if let Err(e) = drawn {
                let gone = unsafe { g.dev.GetDeviceRemovedReason() };
                if gone.is_err() {
                    return gone;
                }
                (sh.log)(format!("Preview: {e:?}"));
            }
            if let Some(us) = crate::bell::lag() {
                let was = sh.lag.load(Relaxed);
                sh.lag.store(if was == 0 { us } else { (was * 15 + us) / 16 }, Relaxed);
            }
        }

        // Streams, recordings, scene changes and the virtual camera need a steady pace. Otherwise the
        // next round starts when something new arrives, and this is only for looking after things.
        let pace = (0..2).filter_map(|i| enc[i].as_ref().map(|e| e.set.fps)).max().unwrap_or(0);
        let want = pace.max(if change.is_some() { 60 } else if cam.is_some() { 30 } else { 10 });
        let spent = sh.us() - now;
        sh.work[0].fetch_max(spent, Relaxed);
        sh.work[1].fetch_add(spent, Relaxed);
        sh.work[2].fetch_add(1, Relaxed);
        if want != rate {
            (rate, start, tick, on_time) = (want, sh.us(), 0, true);
        }
        if on_time {
            tick += 1;
        }
        let due = start + tick * 1_000_000 / rate as u64;
        // While you play and stream, the preview goes along with the stream's rounds.
        let eager = !hidden && !nothing && !(away && pace > 0);
        let now = sh.us();
        if due > now {
            let open = next_view.saturating_sub(EARLY);
            if eager && open > now && open < due {
                waiter.wait(open - now, false); // the limit: nothing can be shown before then anyway
            }
            let now = sh.us();
            let behind = eager && now >= open && (g.stamp.load(Relaxed) != seen_at.0 || sh.moved.load(Relaxed) != bars); // already have something to show
            if due > now && !behind {
                waiter.wait(due - now, eager && now >= open);
            }
            on_time = sh.us() + 200 >= due;
        } else {
            on_time = true;
            if now - due > 1_000_000 / rate as u64 {
                let lost = (now - due) * rate as u64 / 1_000_000;
                if enc.iter().any(|e| e.is_some()) {
                    sh.missed.fetch_add(lost, Relaxed);
                }
                tick += lost;
            }
        }
    }
    Ok(())
}

/// Open what the scenes use and close what they don't.
fn sync_sources(src: &mut Sources, st: &State, sh: &Shared, g: &Gpu) {
    let all: Vec<_> = st.scenes.iter().flat_map(|s| &s.src).collect();
    let used: HashSet<&str> = all.iter().filter(|s| !s.target.is_empty()).map(|s| s.target.as_str()).collect();
    for id in &used {
        if id.starts_with("cam:") {
            let need = (camera_size(st, id), (0..2).filter(|i| output(st, *i).on).map(|i| output(st, i).fps()).max().unwrap_or(60));
            src.cams.entry(id.to_string()).or_insert_with(|| Camera::new(id, g, need));
            let c = src.cams.get_mut(*id).unwrap();
            c.need(need.0, need.1);
            c.delay(st.camera_delay(id));
        } else if id.starts_with("mon:") || id.starts_with("win:") {
            src.screens.entry(id.to_string()).or_insert_with(|| ScreenCapture::new(id));
        }
    }
    let webs: HashSet<&str> = all.iter().filter(|s| is_page(&s.kind)).map(|s| s.id.as_str()).collect();
    for id in &webs {
        src.webs.entry(id.to_string()).or_insert_with(|| ScreenCapture::new(&format!("web:{id}")));
    }
    src.webs.retain(|k, _| webs.contains(k.as_str()));
    src.screens.retain(|k, _| used.contains(k.as_str()));
    src.cams.retain(|k, _| used.contains(k.as_str()));
    let ids: HashSet<&str> = all.iter().map(|s| s.id.as_str()).chain(used.iter().copied()).collect();
    src.pics.retain(|k, _| ids.contains(k.as_str()));
    sh.problems.lock().unwrap().retain(|k, _| ids.contains(k.as_str()) || st.ch.iter().any(|c| c.id == *k));
}

fn sound_loop(sh: &Arc<Shared>) {
    fast_thread("Pro Audio");
    const N: usize = 1024;
    let mut caps: HashMap<String, Capture> = HashMap::new();
    let mut mixer = Mixer::default();
    let mut bank = Bank::new(AUDIO_KBPS);
    let silence = vec![0.0; N * 2];
    let (start, mut blocks) = (sh.us(), 0u64);
    let (mut shown, mut heard) = (0, 0);
    let mut peaks: HashMap<String, [f32; 2]> = HashMap::new();
    let mut used = sh.us();
    while !sh.quit.load(Relaxed) {
        let st = sh.state.read().unwrap().clone();
        // Nothing is made and nobody is looking at the meters: let go of the mic and the rest until one of them changes.
        let gone = sh.mini.load(Relaxed) || st.eco && sh.hidden.load(Relaxed);
        if !gone || st.keep || sh.tracks.iter().any(|t| t.lock().unwrap().busy()) {
            used = sh.us();
        } else if sh.us() - used > 5_000_000 {
            caps.clear();
            peaks.clear();
            bank.clear();
            std::thread::sleep(Duration::from_millis(50));
            blocks = (sh.us() - start) * 48 / 1000 / N as u64; // carry on from now
            continue;
        }
        let files = |t: &str| t == "vid:files";
        caps.retain(|id, c| st.ch.iter().any(|x| x.id == *id && x.target == c.target));
        for c in st.ch.iter().filter(|c| !c.target.is_empty() && !files(&c.target)) {
            let cap = caps.entry(c.id.clone()).or_insert_with(|| Capture::new(&c.target));
            sh.problem(&c.id, cap.error.lock().unwrap().clone());
        }
        let block_at = start + blocks * N as u64 * 1000 / 48;
        let mut video = false;
        let split: HashSet<String> = sh.tracks.iter().flat_map(|t| t.lock().unwrap().rec.as_ref().map(|r| r.split()).unwrap_or_default()).collect();
        let m = mixer.mix(&st.ch, N, !split.is_empty(), |id, b| {
            if let Some(c) = caps.get(id) {
                c.feed.lock().unwrap().pull(b);
            } else if !video && st.ch.iter().any(|c| c.id == id && files(&c.target)) {
                video = true; // one channel gets the sound, even if someone adds two
                crate::player::pull_sound(b);
            }
        });
        for (id, p) in m.peaks {
            let e = peaks.entry(id).or_default();
            *e = [e[0].max(p[0]), e[1].max(p[1])];
        }
        let want = [sh.tracks.iter().any(|t| t.lock().unwrap().live.is_some()), sh.tracks.iter().any(|t| t.lock().unwrap().busy())];
        // Live, recording and clips, the Twitch VOD, then sounds recorded by themselves. A channel that's
        // removed mid-recording goes quiet on its track; one added later is only in the mix.
        let mut mixes: Vec<(&str, &[f32])> = Vec::with_capacity(3 + split.len());
        if want[0] {
            mixes.extend([("live", &m.live[..]), ("vod", &m.vod[..])]);
        }
        if want[1] {
            mixes.push(("rec", &m.rec[..]));
        }
        let names: Vec<(String, &String)> = split.iter().map(|id| (format!("track {id}"), id)).collect();
        mixes.extend(names.iter().map(|(n, id)| (n.as_str(), m.each.iter().find(|e| e.0 == **id).map_or(&silence[..], |e| &e.1[..]))));
        let made = bank.push(block_at, (PRIME / 2) as u32, &mixes);
        let of = |name: &str| mixes.iter().position(|x| x.0 == name).map_or(&[][..], |i| &made[i][..]);
        for (us, f) in of("live") {
            // The same moment of the VOD's sound. Clocks can round a microsecond apart.
            let vod = of("vod").iter().find(|v| v.0.abs_diff(*us) < 1000).map(|v| &v.1[..]);
            sh.tracks.iter().for_each(|t| t.lock().unwrap().live_audio(*us, f, vod));
        }
        for (us, f) in of("rec") {
            sh.tracks.iter().for_each(|t| t.lock().unwrap().rec_audio(*us, f));
        }
        for (name, id) in &names {
            for (us, f) in of(name) {
                sh.tracks.iter().for_each(|t| t.lock().unwrap().rec_each(id, *us, f));
            }
        }
        let now = sh.us();
        if sh.hidden.load(Relaxed) || sh.mini.load(Relaxed) {
            peaks.clear(); // nobody is watching the meters
            // Each block of sound is a new picture of the meters, or every second one behind a game. When the page
            // draws them itself, or the graphics card is busy, there are fewer.
        } else if now - shown > st.vu.every(sh.away.load(Relaxed), sh.ease.load(Relaxed) > 0, sh.levels.load(Relaxed)) {
            shown = now;
            if !sh.levels.load(Relaxed) {
                // The engine draws them under the page, which costs next to nothing.
                let (moved, hot) = sh.meters.lock().unwrap().step(now, &peaks, st.vu.fall());
                for id in hot.iter().filter(|id| st.ch.iter().any(|c| c.id == **id && !c.mute)) {
                    (sh.emit)(json!({ "t": "hot", "id": id }));
                }
                if moved {
                    sh.moved.fetch_add(1, Relaxed);
                    crate::bell::picture();
                }
                peaks.retain(|k, _| st.ch.iter().any(|c| c.id == *k));
                peaks.values_mut().for_each(|p| *p = [0.0; 2]);
            } else {
                if peaks.values().any(|p| p[0].max(p[1]) > 0.001) {
                    heard = now;
                }
                // Two seconds of quiet lets the meters fall to nothing. After that there's nothing to show.
                if now - heard < 2_000_000 {
                    let p: serde_json::Map<String, serde_json::Value> = peaks.drain().map(|(k, v)| (k, json!(v.map(|v| (v * 1000.0).round() / 1000.0)))).collect();
                    (sh.emit)(json!({ "t": "peaks", "p": p }));
                }
                peaks.clear();
            }
        }
        blocks += 1;
        let due = start + blocks * N as u64 * 1000 / 48;
        let now = sh.us();
        if due > now {
            std::thread::sleep(Duration::from_micros(due - now));
        } else if now - due > 2_000_000 {
            blocks += (now - due) * 48 / 1000 / N as u64; // the PC was asleep: skip ahead
            bank.clear();
        }
    }
}
