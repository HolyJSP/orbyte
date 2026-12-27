//! Sound capture with WASAPI: microphones, everything you hear, or one app at a time.
use crate::capture::{Choice, exe_of, wide};
use orbyte_core::mixer::Feed;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::*;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Variant::VT_BLOB;
use windows::core::{HSTRING, IUnknown, Interface, Ref, Result, implement};

fn devices() -> Result<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}
fn id_of(d: &IMMDevice) -> Result<String> {
    unsafe {
        let p = d.GetId()?;
        let s = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as _));
        Ok(s)
    }
}
fn name_of(d: &IMMDevice) -> String {
    unsafe { d.OpenPropertyStore(STGM_READ).and_then(|s| s.GetValue(&PKEY_Device_FriendlyName)).map(|v| v.to_string()).unwrap_or_else(|_| "Unknown device".into()) }
}

/// Microphones and other inputs, then what you can hear.
pub fn list_devices() -> Vec<Choice> {
    let mut out = vec![Choice { id: "in:default".into(), name: "Default microphone".into(), note: "Follows your Windows setting".into() }, Choice { id: "out:default".into(), name: "Desktop sound".into(), note: "Everything you hear".into() }, Choice { id: "web:pages".into(), name: "Alerts and web pages".into(), note: "Sound from your web page sources".into() }, Choice { id: "vid:files".into(), name: "Video files".into(), note: "Sound from video sources in your scenes".into() }];
    let mut add = || -> Result<()> {
        unsafe {
            let e = devices()?;
            for (flow, tag, note) in [(eCapture, "in", "Input"), (eRender, "out", "Everything on this output")] {
                let c = e.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE)?;
                for i in 0..c.GetCount()? {
                    let d = c.Item(i)?;
                    out.push(Choice { id: format!("{tag}:{}", id_of(&d)?), name: name_of(&d), note: note.into() });
                }
            }
        }
        Ok(())
    };
    let _ = add();
    out
}

/// Apps that have opened a sound output.
pub fn list_apps() -> Vec<Choice> {
    let mut out: Vec<Choice> = Vec::new();
    let mut add = || -> Result<()> {
        unsafe {
            let c = devices()?.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
            for i in 0..c.GetCount()? {
                let m: IAudioSessionManager2 = c.Item(i)?.Activate(CLSCTX_ALL, None)?;
                let s = m.GetSessionEnumerator()?;
                for j in 0..s.GetCount()? {
                    let pid = s.GetSession(j)?.cast::<IAudioSessionControl2>()?.GetProcessId().unwrap_or(0);
                    let exe = if pid == 0 { String::new() } else { exe_of(pid) };
                    if !exe.is_empty() && !exe.eq_ignore_ascii_case("msedgewebview2.exe") && pid != std::process::id() && !out.iter().any(|o| o.note.eq_ignore_ascii_case(&exe)) {
                        let base = exe.rsplit_once('.').map_or(exe.as_str(), |x| x.0);
                        let mut n = base.chars();
                        let name = n.next().map(|c| c.to_uppercase().collect::<String>() + n.as_str()).unwrap_or_default();
                        out.push(Choice { id: format!("app:{exe}"), name, note: exe });
                    }
                }
            }
        }
        Ok(())
    };
    let _ = add();
    out
}

/// The app's first process. Capturing it includes everything it started (Chrome tabs, for example).
fn root_pid(exe: &str) -> Option<u32> {
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut all = Vec::new();
        let mut ok = Process32FirstW(snap, &mut e).is_ok();
        while ok {
            if wide(&e.szExeFile).eq_ignore_ascii_case(exe) {
                all.push((e.th32ProcessID, e.th32ParentProcessID));
            }
            ok = Process32NextW(snap, &mut e).is_ok();
        }
        let _ = CloseHandle(snap);
        all.iter().find(|(_, parent)| !all.iter().any(|(p, _)| p == parent)).or(all.first()).map(|x| x.0)
    }
}

#[implement(IActivateAudioInterfaceCompletionHandler)]
struct Ready(Sender<()>);
impl IActivateAudioInterfaceCompletionHandler_Impl for Ready_Impl {
    fn ActivateCompleted(&self, _: Ref<IActivateAudioInterfaceAsyncOperation>) -> Result<()> {
        let _ = self.0.send(());
        Ok(())
    }
}

fn app_client(pid: u32) -> Result<IAudioClient> {
    unsafe {
        let mut p = AUDIOCLIENT_ACTIVATION_PARAMS { ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK, ..Default::default() };
        p.Anonymous.ProcessLoopbackParams = AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS { TargetProcessId: pid, ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE };
        // The blob points at `p` on our stack, so it must not be freed by PROPVARIANT's destructor.
        let mut v = std::mem::ManuallyDrop::new(PROPVARIANT::default());
        {
            let raw = &mut *(&mut *v as *mut PROPVARIANT as *mut windows::Win32::System::Com::StructuredStorage::PROPVARIANT);
            let i = &mut *raw.Anonymous.Anonymous;
            i.vt = VT_BLOB;
            i.Anonymous.blob = BLOB { cbSize: size_of_val(&p) as u32, pBlobData: &mut p as *mut _ as *mut u8 };
        }
        let (tx, rx) = channel();
        let h: IActivateAudioInterfaceCompletionHandler = Ready(tx).into();
        let op = ActivateAudioInterfaceAsync(VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK, &IAudioClient::IID, Some(&*v), &h)?;
        rx.recv_timeout(Duration::from_secs(3)).map_err(|_| windows::core::Error::new(E_FAIL, "Windows didn't answer"))?;
        let (mut hr, mut unk): (_, Option<IUnknown>) = (S_OK, None);
        op.GetActivateResult(&mut hr, &mut unk)?;
        hr.ok()?;
        unk.ok_or_else(|| windows::core::Error::from(E_FAIL))?.cast()
    }
}

/// One sound being captured. Keeps trying, so it comes back when an app or device does.
pub struct Capture {
    pub target: String,
    pub feed: Arc<Mutex<Feed>>,
    pub error: Arc<Mutex<Option<String>>>,
    stop: Arc<AtomicBool>,
}

impl Capture {
    pub fn new(target: &str) -> Capture {
        let c = Capture { target: target.into(), feed: Default::default(), error: Default::default(), stop: Default::default() };
        let (t, f, e, s) = (c.target.clone(), c.feed.clone(), c.error.clone(), c.stop.clone());
        let _ = std::thread::Builder::new().name("sound".into()).spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            }
            while !s.load(Relaxed) {
                if let Err(x) = capture(&t, &f, &s, &e) {
                    *e.lock().unwrap() = Some(x.message());
                }
                for _ in 0..10 {
                    if s.load(Relaxed) {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
        });
        c
    }
}
impl Drop for Capture {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
    }
}

fn capture(target: &str, feed: &Mutex<Feed>, stop: &AtomicBool, error: &Mutex<Option<String>>) -> Result<()> {
    unsafe {
        let (kind, id) = target.split_once(':').unwrap_or(("in", "default"));
        let convert = AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
        let web = crate::web::pid().unwrap_or(0);
        let (client, flags) = if kind == "web" {
            if web == 0 {
                return Err(windows::core::Error::new(E_FAIL, "No web page or alert is open"));
            }
            (app_client(web)?, AUDCLNT_STREAMFLAGS_LOOPBACK | convert)
        } else if kind == "app" {
            let pid = root_pid(id).ok_or_else(|| windows::core::Error::new(E_FAIL, "It isn't open right now"))?;
            (app_client(pid)?, AUDCLNT_STREAMFLAGS_LOOPBACK | convert)
        } else {
            let e = devices()?;
            let d = match (kind, id) {
                ("out", "default") => e.GetDefaultAudioEndpoint(eRender, eConsole)?,
                (_, "default") => e.GetDefaultAudioEndpoint(eCapture, eConsole)?,
                _ => e.GetDevice(&HSTRING::from(id))?,
            };
            (d.Activate::<IAudioClient>(CLSCTX_ALL, None)?, if kind == "out" { AUDCLNT_STREAMFLAGS_LOOPBACK | convert } else { convert })
        };
        // 48 kHz stereo float everywhere; Windows converts for us
        let f = WAVEFORMATEX { wFormatTag: 3, nChannels: 2, nSamplesPerSec: 48000, nAvgBytesPerSec: 384000, nBlockAlign: 8, wBitsPerSample: 32, cbSize: 0 };
        client.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, 2_000_000, 0, &f, None)?;
        let cap: IAudioCaptureClient = client.GetService()?;
        client.Start()?;
        *error.lock().unwrap() = None;
        let mut idle = 0;
        while !stop.load(Relaxed) {
            std::thread::sleep(Duration::from_millis(8));
            let mut n = cap.GetNextPacketSize()?;
            idle = if n == 0 { idle + 1 } else { 0 };
            if kind == "app" && idle > 250 {
                idle = 0;
                if root_pid(id).is_none() {
                    return Err(windows::core::Error::new(E_FAIL, "It isn't open right now"));
                }
            }
            if kind == "web" && crate::web::pid() != Some(web) {
                return Ok(()); // the pages were closed or reopened
            }
            while n > 0 {
                let (mut p, mut frames, mut fl) = (std::ptr::null_mut(), 0, 0);
                cap.GetBuffer(&mut p, &mut frames, &mut fl, None, None)?;
                {
                    let mut q = feed.lock().unwrap();
                    if fl & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || p.is_null() {
                        q.push(&vec![0.0; frames as usize * 2]);
                    } else {
                        q.push(std::slice::from_raw_parts(p as *const f32, frames as usize * 2));
                    }
                }
                cap.ReleaseBuffer(frames)?;
                n = cap.GetNextPacketSize()?;
            }
        }
        client.Stop()
    }
}
