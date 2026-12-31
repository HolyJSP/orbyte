//! Direct3D 11: draws sources into each output picture and shows the live preview.
use orbyte_core::look::{Consts, Look, plain};
use orbyte_core::state::Quad;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use windows::Win32::Foundation::{HANDLE, HMODULE, HWND, RECT};
use windows::Win32::Media::MediaFoundation::{IMFDXGIDeviceManager, MFCreateDXGIDeviceManager};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Threading::GetCurrentProcess;
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::core::{Interface, PCSTR, Result, s, w};

const SHADER: &str = include_str!("scene.hlsl");

/// A picture that can be both drawn into and drawn from.
pub struct Target {
    pub tex: ID3D11Texture2D,
    rtv: ID3D11RenderTargetView,
    pub pic: Pic,
}
/// Something that can be drawn.
#[derive(Clone)]
pub struct Pic {
    pub srv: ID3D11ShaderResourceView,
    pub w: u32,
    pub h: u32,
    pub opaque: bool,
    pub premul: bool,
}

pub struct Gpu {
    pub dev: ID3D11Device,
    pub ctx: ID3D11DeviceContext,
    vs: ID3D11VertexShader,
    ps: ID3D11PixelShader,
    smp: ID3D11SamplerState,
    blend: ID3D11BlendState,
    raster: ID3D11RasterizerState,
    cb: ID3D11Buffer,
    /// Lets cameras and replays decode on the graphics card.
    pub mgr: Option<IMFDXGIDeviceManager>,
    /// Goes up whenever a picture changes, so an unchanged scene isn't drawn again.
    pub stamp: AtomicU64,
    /// Take more care when making a picture smaller. The preview never does: it's only for you.
    pub sharp: AtomicBool,
}

/// Ask Windows to finish our small jobs promptly even while a game keeps the graphics card full.
fn priority(dev: &ID3D11Device) {
    unsafe {
        if let Ok(d) = dev.cast::<IDXGIDevice1>() {
            let _ = d.SetGPUThreadPriority(7);
            let _ = d.SetMaximumFrameLatency(1);
        }
        // HIGH (4). Not every account may set this, so a refusal is fine.
        type Set = unsafe extern "system" fn(HANDLE, i32) -> i32;
        if let Some(f) = GetModuleHandleW(w!("gdi32.dll")).ok().and_then(|m| GetProcAddress(m, s!("D3DKMTSetProcessSchedulingPriorityClass"))) {
            let f: Set = std::mem::transmute(f);
            f(GetCurrentProcess(), 4);
        }
    }
}
fn manager(dev: &ID3D11Device) -> Option<IMFDXGIDeviceManager> {
    unsafe {
        let (mut token, mut m) = (0, None);
        MFCreateDXGIDeviceManager(&mut token, &mut m).ok()?;
        let m = m?;
        m.ResetDevice(dev, token).ok()?;
        Some(m)
    }
}

/// Is this source's picture there, with no see-through parts?
pub fn solid(q: &Quad, pics: &HashMap<String, Pic>) -> bool {
    q.kind == "bg" || pics.get(if q.target.is_empty() { &q.source } else { &q.target }).is_some_and(|p| p.opaque)
}

pub fn color(hex: &str) -> [f32; 4] {
    let n = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0x334a66);
    [(n >> 16 & 255) as f32 / 255.0, (n >> 8 & 255) as f32 / 255.0, (n & 255) as f32 / 255.0, 1.0]
}

fn compile(entry: PCSTR, target: PCSTR) -> Result<Vec<u8>> {
    unsafe {
        let mut blob = None;
        D3DCompile(SHADER.as_ptr() as _, SHADER.len(), None, None, None, entry, target, 0, 0, &mut blob, None)?;
        let b = blob.unwrap();
        Ok(std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()).to_vec())
    }
}

impl Gpu {
    pub fn new() -> Result<Gpu> {
        unsafe {
            let (mut dev, mut ctx) = (None, None);
            let flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT;
            let make = |kind, flags, dev: &mut Option<ID3D11Device>, ctx: &mut Option<ID3D11DeviceContext>| {
                D3D11CreateDevice(None, kind, HMODULE::default(), flags, Some(&[D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_11_0]), D3D11_SDK_VERSION, Some(dev), None, Some(ctx))
            };
            // Some basic drivers have no video support; the app still previews without it.
            make(D3D_DRIVER_TYPE_HARDWARE, flags, &mut dev, &mut ctx)
                .or_else(|_| make(D3D_DRIVER_TYPE_HARDWARE, D3D11_CREATE_DEVICE_BGRA_SUPPORT, &mut dev, &mut ctx))
                .or_else(|_| make(D3D_DRIVER_TYPE_WARP, D3D11_CREATE_DEVICE_BGRA_SUPPORT, &mut dev, &mut ctx))?;
            let (dev, ctx) = (dev.unwrap(), ctx.unwrap());
            // Encoders use this device from their own threads.
            let _ = dev.cast::<ID3D11Multithread>()?.SetMultithreadProtected(true);

            let (v, p) = (compile(s!("vs"), s!("vs_4_0"))?, compile(s!("ps"), s!("ps_4_0"))?);
            let (mut vs, mut ps, mut smp, mut blend, mut raster, mut cb) = (None, None, None, None, None, None);
            dev.CreateVertexShader(&v, None, Some(&mut vs))?;
            dev.CreatePixelShader(&p, None, Some(&mut ps))?;
            dev.CreateSamplerState(
                &D3D11_SAMPLER_DESC { Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR, AddressU: D3D11_TEXTURE_ADDRESS_CLAMP, AddressV: D3D11_TEXTURE_ADDRESS_CLAMP, AddressW: D3D11_TEXTURE_ADDRESS_CLAMP, MaxLOD: f32::MAX, ..Default::default() },
                Some(&mut smp),
            )?;
            let mut bd = D3D11_BLEND_DESC::default();
            bd.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
                BlendEnable: true.into(),
                SrcBlend: D3D11_BLEND_SRC_ALPHA,
                DestBlend: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOp: D3D11_BLEND_OP_ADD,
                SrcBlendAlpha: D3D11_BLEND_ONE,
                DestBlendAlpha: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOpAlpha: D3D11_BLEND_OP_ADD,
                RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
            };
            dev.CreateBlendState(&bd, Some(&mut blend))?;
            dev.CreateRasterizerState(&D3D11_RASTERIZER_DESC { FillMode: D3D11_FILL_SOLID, CullMode: D3D11_CULL_NONE, ScissorEnable: true.into(), ..Default::default() }, Some(&mut raster))?;
            dev.CreateBuffer(&D3D11_BUFFER_DESC { ByteWidth: size_of::<Consts>() as u32, Usage: D3D11_USAGE_DEFAULT, BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32, ..Default::default() }, None, Some(&mut cb))?;
            priority(&dev);
            let mgr = manager(&dev);
            Ok(Gpu { mgr, stamp: AtomicU64::new(1), sharp: AtomicBool::new(true), dev, ctx, vs: vs.unwrap(), ps: ps.unwrap(), smp: smp.unwrap(), blend: blend.unwrap(), raster: raster.unwrap(), cb: cb.unwrap() })
        }
    }

    pub fn changed(&self) {
        self.stamp.fetch_add(1, Relaxed);
    }
    pub fn name(&self) -> String {
        unsafe {
            let desc = self.dev.cast::<IDXGIDevice>().and_then(|d| d.GetAdapter()).and_then(|a| a.GetDesc());
            desc.map(|d| String::from_utf16_lossy(&d.Description).trim_end_matches('\0').to_string()).unwrap_or_default()
        }
    }

    /// Who made the graphics card: 0x10de is NVIDIA, 0x1002 AMD, 0x8086 Intel.
    pub fn vendor(&self) -> u32 {
        unsafe { self.dev.cast::<IDXGIDevice>().and_then(|d| d.GetAdapter()).and_then(|a| a.GetDesc()).map_or(0, |d| d.VendorId) }
    }

    pub fn texture(&self, w: u32, h: u32, bind: u32, data: Option<&[u8]>) -> Result<ID3D11Texture2D> {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: w,
            Height: h,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: bind,
            ..Default::default()
        };
        let init = data.map(|d| D3D11_SUBRESOURCE_DATA { pSysMem: d.as_ptr() as _, SysMemPitch: w * 4, SysMemSlicePitch: 0 });
        let mut t = None;
        unsafe { self.dev.CreateTexture2D(&desc, init.as_ref().map(|i| i as *const _), Some(&mut t))? };
        Ok(t.unwrap())
    }

    pub fn pic(&self, tex: &ID3D11Texture2D, w: u32, h: u32, opaque: bool) -> Result<Pic> {
        let mut srv = None;
        unsafe { self.dev.CreateShaderResourceView(tex, None, Some(&mut srv))? };
        Ok(Pic { srv: srv.unwrap(), w, h, opaque, premul: false })
    }

    pub fn target(&self, w: u32, h: u32) -> Result<Target> {
        let tex = self.texture(w, h, (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32, None)?;
        let mut rtv = None;
        unsafe { self.dev.CreateRenderTargetView(&tex, None, Some(&mut rtv))? };
        let pic = self.pic(&tex, w, h, true)?;
        Ok(Target { tex, rtv: rtv.unwrap(), pic })
    }

    /// Start drawing into a picture, cleared to `bg`.
    fn begin(&self, rtv: &ID3D11RenderTargetView, w: u32, h: u32, bg: [f32; 4]) {
        unsafe {
            let c = &self.ctx;
            c.PSSetShaderResources(0, Some(&[None])); // the target may have been a source last time
            c.OMSetRenderTargets(Some(&[Some(rtv.clone())]), None);
            c.ClearRenderTargetView(rtv, &bg);
            c.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: w as f32, Height: h as f32, MaxDepth: 1.0, ..Default::default() }]));
            c.RSSetState(&self.raster);
            c.OMSetBlendState(&self.blend, None, u32::MAX);
            c.IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
            c.VSSetShader(&self.vs, None);
            c.PSSetShader(&self.ps, None);
            c.PSSetSamplers(0, Some(&[Some(self.smp.clone())]));
            c.VSSetConstantBuffers(0, Some(&[Some(self.cb.clone())]));
            c.PSSetConstantBuffers(0, Some(&[Some(self.cb.clone())]));
        }
    }

    fn put(&self, size: (u32, u32), k: &Consts, clip: [f32; 4], pic: Option<&Pic>) {
        let (w, h) = (size.0 as f32, size.1 as f32);
        let r = RECT { left: (clip[0] * w).round() as i32, top: (clip[1] * h).round() as i32, right: ((clip[0] + clip[2]) * w).round() as i32, bottom: ((clip[1] + clip[3]) * h).round() as i32 };
        unsafe {
            self.ctx.UpdateSubresource(&self.cb, 0, None, k as *const _ as _, 0, 0);
            self.ctx.RSSetScissorRects(Some(&[r]));
            self.ctx.PSSetShaderResources(0, Some(&[pic.map(|p| p.srv.clone())]));
            self.ctx.Draw(4, 0);
        }
    }
    fn quad(&self, size: (u32, u32), rect: [f32; 4], clip: [f32; 4], uv: [f32; 4], pic: Option<&Pic>, tint: [f32; 4]) {
        let mode = [pic.is_none() as u8 as f32, pic.is_some_and(|p| p.opaque) as u8 as f32, pic.is_some_and(|p| p.premul) as u8 as f32];
        self.put(size, &plain((size.0 as f32, size.1 as f32), rect, uv, tint, mode), clip, pic);
    }

    /// Draw a scene into an output picture.
    pub fn scene(&self, t: &Target, quads: &[Quad], pics: &HashMap<String, Pic>) {
        let size = (t.pic.w, t.pic.h);
        let px = (size.0 as f32, size.1 as f32);
        self.begin(&t.rtv, size.0, size.1, [0.0, 0.0, 0.0, 1.0]);
        for (q, _) in quads.iter().zip(orbyte_core::lean::buried(quads, |q| solid(q, pics))).filter(|x| !x.1) {
            let (solid, frame) = ((q.kind == "bg").then(|| color(&q.hue)), q.kind == "frame");
            let pic = if solid.is_some() || frame { None } else { Some(pics.get(if q.target.is_empty() { &q.source } else { &q.target })) };
            let pic = match pic {
                Some(None) => continue, // nothing to show yet
                Some(p) => p,
                None => None,
            };
            let solid = solid.or(frame.then_some([0.0, 0.0, 0.0, 1.0]));
            let mut k = q.look.consts(px, q.rect, solid, pic.map(|p| (p.w as f32 / p.h.max(1) as f32, p.opaque, p.premul)), frame, q.mask);
            k[13][3] = self.sharp.load(Relaxed) as u8 as f32;
            self.put(size, &k, q.clip, pic);
        }
    }

    /// Mix two finished pictures for a scene change; `t` runs 0 to 1.
    pub fn blend(&self, out: &Target, from: &Pic, to: &Pic, t: f32, how: &str) {
        let (size, all, uv, one) = ((out.pic.w, out.pic.h), [0.0, 0.0, 1.0, 1.0], [0.0, 0.0, 1.0, 1.0], [1.0; 4]);
        self.begin(&out.rtv, size.0, size.1, [0.0, 0.0, 0.0, 1.0]);
        match how {
            "slide" => {
                self.quad(size, [-t, 0.0, 1.0, 1.0], all, uv, Some(from), one);
                self.quad(size, [1.0 - t, 0.0, 1.0, 1.0], all, uv, Some(to), one);
            }
            "wipe" => {
                self.quad(size, all, all, uv, Some(from), one);
                self.quad(size, all, [0.0, 0.0, t, 1.0], uv, Some(to), one);
            }
            "black" => {
                let (p, a) = if t < 0.5 { (from, 1.0 - t * 2.0) } else { (to, t * 2.0 - 1.0) };
                self.quad(size, all, all, uv, Some(p), [1.0, 1.0, 1.0, a]);
            }
            _ => {
                self.quad(size, all, all, uv, Some(from), one);
                self.quad(size, all, all, uv, Some(to), [1.0, 1.0, 1.0, t]);
            }
        }
    }

    /// A stinger: one scene with an animation frame covering the whole picture.
    pub fn sting(&self, out: &Target, scene: &Pic, over: &Pic) {
        let (size, all) = ((out.pic.w, out.pic.h), [0.0, 0.0, 1.0, 1.0]);
        self.begin(&out.rtv, size.0, size.1, [0.0, 0.0, 0.0, 1.0]);
        self.quad(size, all, all, all, Some(scene), [1.0; 4]);
        let (o, p) = (size.0 as f32 / size.1 as f32, over.w as f32 / over.h.max(1) as f32);
        let uv = if p > o { [(1.0 - o / p) / 2.0, 0.0, o / p, 1.0] } else { [0.0, (1.0 - p / o) / 2.0, 1.0, p / o] };
        self.quad(size, all, all, uv, Some(over), [1.0; 4]);
    }

    /// Copy a picture back to memory (BGRA, tightly packed). Used by the self-test.
    pub fn read(&self, t: &Target) -> Result<Vec<u8>> {
        unsafe {
            let mut d = D3D11_TEXTURE2D_DESC::default();
            t.tex.GetDesc(&mut d);
            (d.Usage, d.BindFlags, d.CPUAccessFlags, d.MiscFlags) = (D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32, 0);
            let mut s = None;
            self.dev.CreateTexture2D(&d, None, Some(&mut s))?;
            let s = s.unwrap();
            self.ctx.CopyResource(&s, &t.tex);
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            self.ctx.Map(&s, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
            let mut out = Vec::with_capacity((d.Width * d.Height * 4) as usize);
            for y in 0..d.Height as usize {
                out.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), d.Width as usize * 4));
            }
            self.ctx.Unmap(&s, 0);
            Ok(out)
        }
    }
}

/// Where the interface wants the live picture, in window pixels.
#[derive(serde::Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Layout {
    /// The whole preview dock, then each picture. Zero-sized ones are hidden.
    pub panel: [f32; 4],
    pub l: [f32; 4],
    pub v: [f32; 4],
    /// Studio mode: what viewers see, beside the scene being edited.
    pub pl: [f32; 4],
    pub pv: [f32; 4],
    pub bg: String,
    pub fill: String,
    /// The boxes the sound meters sit in, back to front. The page is see-through there.
    pub wells: Vec<Well>,
    pub meters: Vec<Meter>,
    /// Left and right by themselves, one above the other.
    #[serde(default)]
    pub two: bool,
    /// The part of the list you can see right now.
    pub list: [f32; 4],
    /// Bar, louder, too loud, empty, gaps, mark.
    pub ink: [String; 6],
    /// The page draws the meters itself, so it needs to hear how loud everything is.
    pub levels: bool,
}
#[derive(serde::Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Well {
    pub r: [f32; 4],
    pub rad: f32,
    pub c: String,
}
#[derive(serde::Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Meter {
    pub id: String,
    pub r: [f32; 4],
    /// Muted, or not in this scene.
    pub dim: bool,
}

/// The window's own surface, underneath the see-through interface.
pub struct Preview {
    chain: IDXGISwapChain1,
    rtv: Option<ID3D11RenderTargetView>,
    size: (u32, u32),
}

impl Preview {
    pub fn new(g: &Gpu, hwnd: HWND, w: u32, h: u32) -> Result<Preview> {
        unsafe {
            let f: IDXGIFactory2 = g.dev.cast::<IDXGIDevice>()?.GetAdapter()?.GetParent()?;
            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: w.max(1),
                Height: h.max(1),
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 3, // one on screen, one waiting, one to draw in: drawing never has to wait
                Scaling: DXGI_SCALING_NONE,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL, // lets us say which part changed
                AlphaMode: DXGI_ALPHA_MODE_IGNORE,
                ..Default::default()
            };
            let chain = f.CreateSwapChainForHwnd(&g.dev, hwnd, &desc, None, None)?;
            let _ = f.MakeWindowAssociation(hwnd, DXGI_MWA_NO_ALT_ENTER);
            Ok(Preview { chain, rtv: None, size: (w.max(1), h.max(1)) })
        }
    }

    /// `level` says how far each meter reaches. `only` is what changed since last time: the pictures, the meters
    /// or both. Windows then puts just that part of the window together again.
    pub fn draw(&mut self, g: &Gpu, size: (u32, u32), at: &Layout, show: &[([f32; 4], Option<&Pic>)], level: &dyn Fn(&str) -> [(f32, f32); 2], only: Option<(bool, bool)>) -> Result<()> {
        if size.0 == 0 || size.1 == 0 {
            return Ok(()); // minimized
        }
        unsafe {
            let mut only = only;
            if size != self.size {
                only = None;
                self.rtv = None;
                g.ctx.OMSetRenderTargets(None, None);
                self.chain.ResizeBuffers(0, size.0, size.1, DXGI_FORMAT_UNKNOWN, DXGI_SWAP_CHAIN_FLAG(0))?;
                self.size = size;
            }
            if self.rtv.is_none() {
                let b: ID3D11Texture2D = self.chain.GetBuffer(0)?;
                g.dev.CreateRenderTargetView(&b, None, Some(&mut self.rtv))?;
                only = None;
            }
            g.begin(self.rtv.as_ref().unwrap(), size.0, size.1, color(&at.bg));
            let rel = |r: [f32; 4]| [r[0] / size.0 as f32, r[1] / size.1 as f32, r[2] / size.0 as f32, r[3] / size.1 as f32];
            if at.panel[2] > 0.0 {
                let p = rel(at.panel);
                g.quad(size, p, p, [0.0; 4], None, color(&at.fill));
                for &(r, pic) in show {
                    if let (true, Some(pic)) = (r[2] > 0.0, pic) {
                        g.quad(size, rel(r), p, [0.0, 0.0, 1.0, 1.0], Some(pic), [1.0; 4]);
                    }
                }
            }
            let px = (size.0 as f32, size.1 as f32);
            let look = |rad: f32, r: [f32; 4]| Look { shape: orbyte_core::look::Shape::Round, r: 200.0 * rad / r[2].min(r[3]).max(1.0), ..Default::default() };
            for w in at.wells.iter().filter(|w| w.r[2] > 0.0) {
                let r = rel(w.r);
                g.put(size, &look(w.rad, w.r).consts(px, r, Some(color(&w.c)), None, false, None), r, None);
            }
            for m in at.meters.iter().filter(|m| m.r[2] > 0.0) {
              let [l, r] = level(&m.id);
              let gap = (m.r[3] / 6.0).round();
              let half = (m.r[3] - gap) / 2.0;
              let rows = if at.two { vec![(l, [m.r[0], m.r[1], m.r[2], half]), (r, [m.r[0], m.r[1] + half + gap, m.r[2], half])] } else { vec![((l.0.max(r.0), l.1.max(r.1)), m.r)] };
              for ((n, top), row) in rows {
                let [x, y, w, h] = row;
                let pill = Some(orbyte_core::look::Mask { rect: rel(row), shape: orbyte_core::look::Shape::Round, r: 100.0 });
                let part = |from: f32, to: f32, ink: usize, a: f32| {
                    if to > from {
                        let r = rel([x + from * w, y, (to - from) * w, h]);
                        let mut c = color(&at.ink[ink]);
                        c[3] = a;
                        // Never past the edge of the list while it's scrolled.
                        let (t, b) = (y.max(at.list[1]), (y + h).min(at.list[1] + at.list[3]));
                        if b > t {
                            g.put(size, &Look::default().consts(px, r, Some(c), None, false, pill), rel([x, t, w, b - t]), None);
                        }
                    }
                };
                let a = if m.dim { 0.2 } else { 1.0 };
                part(0.0, 1.0, 3, 1.0);
                part(0.0, n.min(0.625), 0, a);
                part(0.625, n.min(0.83), 1, a);
                part(0.83, n, 2, a);
                part(0.625 - 1.0 / w, 0.625 + 1.0 / w, 4, 1.0);
                part(0.83 - 1.0 / w, 0.83 + 1.0 / w, 4, 1.0);
                if top >= 0.03 {
                    part(top.min(1.0 - 2.0 / w), (top + 2.0 / w).min(1.0), 5, 1.0);
                }
              }
            }
            if let Some((pictures, meters)) = only {
                let mut l: Vec<RECT> = vec![];
                let mut add = |r: [f32; 4]| {
                    let (x0, y0) = (r[0].floor().clamp(0.0, px.0) as i32, r[1].floor().clamp(0.0, px.1) as i32);
                    let (x1, y1) = ((r[0] + r[2]).ceil().clamp(0.0, px.0) as i32, (r[1] + r[3]).ceil().clamp(0.0, px.1) as i32);
                    if x1 > x0 && y1 > y0 {
                        l.push(RECT { left: x0, top: y0, right: x1, bottom: y1 });
                    }
                };
                if pictures {
                    show.iter().for_each(|s| add(s.0));
                }
                if meters {
                    at.meters.iter().for_each(|m| add(m.r));
                }
                if !l.is_empty() {
                    let p = DXGI_PRESENT_PARAMETERS { DirtyRectsCount: l.len() as u32, pDirtyRects: l.as_mut_ptr(), ..Default::default() };
                    if self.chain.Present1(0, DXGI_PRESENT(0), &p).is_ok() {
                        return Ok(());
                    }
                }
            }
            self.chain.Present(0, DXGI_PRESENT(0)).ok()
        }
    }
}
