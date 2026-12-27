//! Sends the landscape picture to the virtual camera, and adds or removes that camera in Windows.
use crate::gpu::{Gpu, Pic, Target};
use orbyte_core::camera::{BYTES, NAME, Shared};
use std::path::PathBuf;
use windows::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::Memory::*;
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::core::{HRESULT, HSTRING, Result, s};

pub struct Camera {
    map: HANDLE,
    view: MEMORY_MAPPED_VIEW_ADDRESS,
    mem: Shared,
    small: Target,
    read: [ID3D11Texture2D; 2],
    n: usize,
    pub size: (u32, u32),
}

impl Camera {
    pub fn new(g: &Gpu, w: u32, h: u32) -> Result<Camera> {
        unsafe {
            let map = CreateFileMappingW(INVALID_HANDLE_VALUE, None, PAGE_READWRITE, 0, BYTES as u32, &HSTRING::from(NAME))?;
            let view = MapViewOfFile(map, FILE_MAP_WRITE, 0, 0, BYTES);
            if view.Value.is_null() {
                let e = windows::core::Error::from_thread();
                let _ = CloseHandle(map);
                return Err(e);
            }
            let make = || {
                let d = D3D11_TEXTURE2D_DESC { Width: w, Height: h, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_STAGING, BindFlags: 0, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, MiscFlags: 0 };
                let mut t = None;
                g.dev.CreateTexture2D(&d, None, Some(&mut t)).map(|_| t.unwrap())
            };
            Ok(Camera { map, view, mem: Shared::over(view.Value as _), small: g.target(w, h)?, read: [make()?, make()?], n: 0, size: (w, h) })
        }
    }
    /// Reads back the picture from last time, so the graphics card is never waited for.
    pub fn push(&mut self, g: &Gpu, pic: &Pic) -> Result<()> {
        g.blend(&self.small, pic, pic, 1.0, "fade");
        let (w, h) = self.size;
        unsafe {
            g.ctx.CopyResource(&self.read[self.n % 2], &self.small.tex);
            self.n += 1;
            if self.n > 1 {
                let t = &self.read[self.n % 2];
                let mut m = D3D11_MAPPED_SUBRESOURCE::default();
                g.ctx.Map(t, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
                let d = std::slice::from_raw_parts(m.pData as *const u8, m.RowPitch as usize * h as usize);
                self.mem.write(d, m.RowPitch as usize, w as usize, h as usize, GetTickCount64());
                g.ctx.Unmap(t, 0);
            }
        }
        Ok(())
    }
}
impl Drop for Camera {
    fn drop(&mut self) {
        unsafe {
            let _ = UnmapViewOfFile(self.view);
            let _ = CloseHandle(self.map);
        }
    }
}

const FILE: &str = "orbyte-camera.dll";
/// Programs load it from here. Only administrators can write there, so nothing can swap it.
fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("ProgramFiles").unwrap_or_default()).join("Orbyte").join(FILE)
}
fn ours() -> Option<PathBuf> {
    std::env::current_exe().ok().map(|e| e.with_file_name(FILE)).filter(|p| p.is_file())
}
/// None when it isn't added; otherwise whether it's the version that came with this Orbyte.
pub fn installed() -> Option<bool> {
    let there = std::fs::read(home()).ok()?;
    Some(ours().is_none_or(|o| std::fs::read(o).is_ok_and(|d| d == there)))
}

/// Runs as administrator, started by `ask`. The exit code says how it went.
pub fn install(add: bool) -> i32 {
    let go = || -> std::result::Result<(), i32> {
        let to = home();
        if add {
            let from = ours().ok_or(2)?;
            std::fs::create_dir_all(to.parent().unwrap()).map_err(|_| 3)?;
            // A program using the camera keeps the old file open, but Windows lets it be renamed.
            let _ = std::fs::remove_file(to.with_extension("old"));
            let _ = std::fs::rename(&to, to.with_extension("old"));
            std::fs::copy(from, &to).map_err(|_| 3)?;
        }
        unsafe {
            let m = LoadLibraryW(&HSTRING::from(to.as_os_str())).map_err(|_| 4)?;
            let f = GetProcAddress(m, if add { s!("DllRegisterServer") } else { s!("DllUnregisterServer") }).ok_or(4)?;
            let f: unsafe extern "system" fn() -> HRESULT = std::mem::transmute(f);
            f().ok().map_err(|_| 5)?;
        }
        if !add {
            let _ = std::fs::rename(&to, to.with_extension("old"));
        }
        Ok(())
    };
    go().err().unwrap_or(0)
}

/// Ask for administrator rights and add or remove the camera. Waits until it's done.
pub fn ask(add: bool) -> std::result::Result<(), String> {
    use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
    use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
    if add && ours().is_none() {
        return Err(format!("{FILE} is missing. Unzip the whole Orbyte folder again."));
    }
    let exe = HSTRING::from(std::env::current_exe().map_err(|e| e.to_string())?.as_os_str());
    let arg = HSTRING::from(if add { "--camera-add" } else { "--camera-remove" });
    let verb = HSTRING::from("runas");
    unsafe {
        let mut i = SHELLEXECUTEINFOW { cbSize: size_of::<SHELLEXECUTEINFOW>() as u32, fMask: SEE_MASK_NOCLOSEPROCESS, lpVerb: windows::core::PCWSTR(verb.as_ptr()), lpFile: windows::core::PCWSTR(exe.as_ptr()), lpParameters: windows::core::PCWSTR(arg.as_ptr()), ..Default::default() };
        ShellExecuteExW(&mut i).map_err(|_| "Windows needs your OK to change the camera, so nothing was changed")?;
        WaitForSingleObject(i.hProcess, 60_000);
        let mut code = 1;
        let _ = GetExitCodeProcess(i.hProcess, &mut code);
        let _ = CloseHandle(i.hProcess);
        match code {
            0 => Ok(()),
            3 => Err("The camera file couldn't be copied. Close programs that use the camera and try again.".into()),
            c => Err(format!("The camera couldn't be changed (code {c})")),
        }
    }
}
