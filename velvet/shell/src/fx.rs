//! Screen animations: a shortcut breaks the whole screen apart and brings it back. The screen is copied, cut into
//! pieces moved on the GPU over everything else, and the last frame is the screen again. Nothing underneath changes.
//!   sword: four strokes shatter it like glass;  hole: a black hole eats the desktop thing by thing;  dust: embers.
use crate::{monitors, wins};
use std::cell::{Cell, RefCell};
use std::mem::size_of;
use std::rc::Rc;
use std::time::Instant;
use velvet_gfx::image::Pixels;
use velvet_gfx::window::{self, Kind, View, Window, post};
use velvet_gfx::{Gpu, Image, Rect, Result, Ui, rect, shader, ui};
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::w;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Effect {
    Sword,
    Hole,
    Dust,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    Icon,
    Widget,
    Window,
    Bar,
}

/// Something of the desktop that falls into the hole on its own.
pub struct Layer {
    pub what: What,
    pub r: Rect,
    /// The window drawn alone, with what others covered.
    pub pic: Option<Pixels>,
}

/// Same layout as the constants of fx/common.hlsl.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Frame {
    res: [f32; 2],
    mid: [f32; 2],
    t: f32,
    s: f32,
    mode: f32,
    ab: f32,
    dim: f32,
    glow: f32,
    light: f32,
    flash: f32,
    glint: f32,
    r: f32,
    disk: f32,
    stars: f32,
    ret: f32,
    maxr: f32,
    spark: f32,
    has_wall: f32,
    kind: f32,
    mask: f32,
    first: f32,
    pad: f32,
}

type Cell16 = [f32; 16];

struct Group {
    kind: f32,
    mask: bool,
    own: Option<ID3D11ShaderResourceView>,
    first: u32,
    count: u32,
}

struct Pass {
    vs: Option<ID3D11VertexShader>,
    ps: ID3D11PixelShader,
}

pub struct Player {
    gpu: Rc<Gpu>,
    effect: Effect,
    w: f32,
    h: f32,
    cap: ID3D11ShaderResourceView,
    wall: Option<ID3D11ShaderResourceView>,
    gone: Option<ID3D11ShaderResourceView>,
    cells: ID3D11ShaderResourceView,
    count: u32,
    groups: Vec<Group>,
    /// When the wallpaper itself starts to fall, and when all is black.
    hole: (f32, f32),
    constants: ID3D11Buffer,
    over: ID3D11BlendState,
    add: ID3D11BlendState,
    raster: ID3D11RasterizerState,
    /// Smooth edges for the shards: four samples a pixel.
    fine: ID3D11Texture2D,
    scene: ID3D11Texture2D,
    pub out: Image,
    piece: Pass,
    more: Vec<Pass>,
}

const STROKES: [f32; 4] = [0.40, 0.78, 1.16, 1.55];
const T0: f32 = 2.05;
const T1: f32 = 3.25;
const T2: f32 = 4.45;

/// Repeatable noise, so a review picture is always the same.
struct Rng(u32);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32
    }
    fn four(&mut self) -> [f32; 4] {
        [self.next(), self.next(), self.next(), self.next()]
    }
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let s = ((x - a) / (b - a)).clamp(0.0, 1.0);
    s * s * (3.0 - 2.0 * s)
}

/// Starts at 1 in the instant `s` and dies away.
fn hit(t: f32, s: f32, k: f32) -> f32 {
    if t >= s { (-(t - s) * k).exp() } else { 0.0 }
}

fn cell(a: [f32; 4], b: [f32; 4], c: [f32; 4], d: [f32; 4]) -> Cell16 {
    let mut o = [0.0; 16];
    for (i, v) in [a, b, c, d].into_iter().flatten().enumerate() {
        o[i] = v;
    }
    o
}

/// Shattered glass: rays out of the middle (along the four strokes too) crossed by uneven rings; each cell breaks in two.
fn shards(w: f32, h: f32) -> Vec<Cell16> {
    use std::f32::consts::PI;
    let mut n = Rng(0x9E37_79B9);
    let (cx, cy, max) = (w / 2.0, h / 2.0, w.hypot(h) / 2.0 * 1.04);
    let strokes = [h.atan2(w), (-h).atan2(-w), h.atan2(-w), (-h).atan2(w), 0.0, PI, PI / 2.0, -PI / 2.0];
    let mut angles = strokes.to_vec();
    angles.extend((0..40).map(|_| n.next() * PI * 2.0 - PI));
    angles.sort_by(f32::total_cmp);
    const N: usize = 12;
    let rings: Vec<f32> = (0..=N).map(|j| max * (j as f32 / N as f32).powf(1.3) * if j == N { 1.15 } else { 0.93 + n.next() * 0.12 }).collect();
    let points: Vec<Vec<[f32; 2]>> = angles
        .iter()
        .map(|a| {
            let fixed = strokes.contains(a);
            rings
                .iter()
                .enumerate()
                .map(|(j, r)| {
                    let a = a + if j > 0 && !fixed { (n.next() - 0.5) * 0.05 } else { 0.0 };
                    [cx + a.cos() * r, cy + a.sin() * r]
                })
                .collect()
        })
        .collect();
    let mut out = vec![];
    for i in 0..angles.len() {
        let next = (i + 1) % angles.len();
        for j in 0..N {
            let (a, b, c, d) = (points[i][j], points[next][j], points[next][j + 1], points[i][j + 1]);
            for t in if n.next() < 0.5 { [[a, b, c], [a, c, d]] } else { [[a, b, d], [b, c, d]] } {
                let m = [(t[0][0] + t[1][0] + t[2][0]) / 3.0, (t[0][1] + t[1][1] + t[2][1]) / 3.0];
                let far = (m[0] - cx).hypot(m[1] - cy) / max;
                out.push(cell([t[0][0], t[0][1], t[1][0], t[1][1]], [t[2][0], t[2][1], t[2][0], t[2][1]], n.four(), [m[0], m[1], far, 0.0]));
            }
        }
    }
    out
}

fn value_noise(x: f32, y: f32) -> f32 {
    let h = |a: f32, b: f32| ((a * 127.1 + b * 311.7).sin() * 43758.547).rem_euclid(1.0);
    let (xi, yi) = (x.floor(), y.floor());
    let (u, v) = (smooth(0.0, 1.0, x - xi), smooth(0.0, 1.0, y - yi));
    (h(xi, yi) * (1.0 - u) + h(xi + 1.0, yi) * u) * (1.0 - v) + (h(xi, yi + 1.0) * (1.0 - u) + h(xi + 1.0, yi + 1.0) * u) * v
}

/// Squares of `size` that cover the screen.
fn tiles(w: f32, h: f32, size: f32) -> impl Iterator<Item = [f32; 4]> {
    let (nx, ny) = ((w / size).ceil() as u32, (h / size).ceil() as u32);
    (0..ny).flat_map(move |y| (0..nx).map(move |x| [x as f32 * size, y as f32 * size, ((x + 1) as f32 * size).min(w), ((y + 1) as f32 * size).min(h)]))
}

fn ash(w: f32, h: f32) -> Vec<Cell16> {
    let mut n = Rng(0x2C1B_3C6D);
    tiles(w, h, (8.0 * h / 1080.0).round().max(6.0))
        .map(|[x, y, x2, y2]| {
            let (cx, cy) = ((x + x2) / 2.0, (y + y2) / 2.0);
            let v = value_noise(cx / w * 5.0, cy / h * 4.0) * 0.7 + value_noise(cx / w * 17.0, cy / h * 13.0) * 0.3;
            let start = 0.3 + cx / w * 1.55 + (v - 0.5) * 0.7 + n.next() * 0.05;
            cell([x, y, x2, y], [x2, y2, x, y2], n.four(), [cx, cy, 0.0, start])
        })
        .collect()
}

/// Burn, black for a moment, and back from right to left.
fn dust_time(t: f32) -> f32 {
    match t {
        ..3.4 => t,
        3.4..3.9 => 3.4,
        3.9..5.8 => 3.4 * (1.0 - smooth(3.9, 5.8, t)),
        _ => 0.0,
    }
}

/// When each thing falls: nearest first; icons, widgets, windows from the front, bars. Returns when all have started.
fn schedule(layers: &[Layer], cx: f32, cy: f32) -> (Vec<(f32, f32)>, f32) {
    let mut when = vec![(0.0, 1.0); layers.len()];
    let far = |i: &usize| (layers[*i].r.cx() - cx).hypot(layers[*i].r.cy() - cy);
    let mut t = 1.15;
    for (what, gap, dur) in [(What::Icon, 0.085, 1.15), (What::Widget, 0.2, 1.3), (What::Window, 0.42, 1.75), (What::Bar, 0.25, 1.35)] {
        let mut of: Vec<usize> = (0..layers.len()).filter(|i| layers[*i].what == what).collect();
        if matches!(what, What::Icon | What::Widget) {
            of.sort_by(|a, b| far(a).total_cmp(&far(b)));
        }
        let gap = f32::min(gap, 1.7 / of.len().max(1) as f32);
        for (n, i) in of.iter().enumerate() {
            when[*i] = (t + n as f32 * gap, dur);
        }
        if let Some(l) = of.last() {
            t = when[*l].0 + (gap * 1.6).min(0.5);
        }
    }
    (when, t)
}

impl Player {
    pub fn new(gpu: &Rc<Gpu>, effect: Effect, screen: &Pixels, wall: Option<&ID3D11Texture2D>, layers: Vec<Layer>) -> Result<Player> {
        let (w, h) = (screen.w as f32, screen.h as f32);
        let s = h / 1080.0;
        let cap = Image::from_pixels(gpu, screen)?;
        let mut groups = vec![];
        let mut hole = (0.0, 0.0);
        let mut gone = None;
        let cells = match effect {
            Effect::Sword => shards(w, h),
            Effect::Dust => ash(w, h),
            Effect::Hole => {
                let mut n = Rng(0x297A_2D39);
                let (when, last) = schedule(&layers, w / 2.0, h / 2.0);
                let from = last + 0.25;
                hole = (from, from + 2.9);
                // The wallpaper goes last, nearest first.
                let max = w.hypot(h) / 2.0 * 1.04;
                let mut all: Vec<Cell16> = tiles(w, h, (26.0 * s).round())
                    .map(|r| {
                        let d = ((r[0] + r[2] - w) / 2.0).hypot((r[1] + r[3] - h) / 2.0) / max;
                        cell(r, r, n.four(), [from + d * 1.9 + n.next() * 0.15, 1.0, 0.0, 1.0])
                    })
                    .collect();
                groups.push(Group { kind: 1.0, mask: false, own: None, first: 0, count: all.len() as u32 });
                gone = Some(Self::gone(gpu, screen.w, screen.h, &layers, &when, 18.0 * s)?);
                // Back to front: icons, widgets, windows (the last first), bars.
                let mut order: Vec<usize> = (0..layers.len()).collect();
                order.sort_by_key(|i| match layers[*i].what {
                    What::Icon => (0, *i),
                    What::Widget => (1, *i),
                    What::Window => (2, layers.len() - *i),
                    What::Bar => (3, *i),
                });
                for i in order {
                    let l = &layers[i];
                    let g = |v: f32, max: f32| (v / (55.0 * s)).round().clamp(2.0, max) as usize;
                    let (nx, ny) = if l.what == What::Icon { (2, 2) } else { (g(l.r.w, 28.0), g(l.r.h, 20.0)) };
                    let seed = n.four();
                    let first = all.len() as u32;
                    let whole = [l.r.x, l.r.y, l.r.right(), l.r.bottom()];
                    let own = l.pic.as_ref().and_then(|p| Image::from_pixels(gpu, p).ok()).and_then(|p| gpu.srv(&p.tex).ok());
                    let always = l.what == What::Window;
                    for y in 0..ny {
                        for x in 0..nx {
                            let at = |x: usize, y: usize| (l.r.x + l.r.w * x as f32 / nx as f32, l.r.y + l.r.h * y as f32 / ny as f32);
                            let ((x0, y0), (x1, y1)) = (at(x, y), at(x + 1, y + 1));
                            all.push(cell([x0, y0, x1, y1], whole, seed, [when[i].0, when[i].1, 0.0, always as u8 as f32]));
                        }
                    }
                    let mask = matches!(l.what, What::Icon | What::Widget);
                    groups.push(Group { kind: if own.is_some() { 2.0 } else { 0.0 }, mask, own, first, count: (nx * ny) as u32 });
                }
                all
            }
        };
        let pass = |vs: Option<&[u8]>, ps: &[u8]| -> Result<Pass> {
            let (mut v, mut p) = (None, None);
            unsafe {
                if let Some(c) = vs {
                    gpu.device.CreateVertexShader(c, None, Some(&mut v))?;
                }
                gpu.device.CreatePixelShader(ps, None, Some(&mut p))?;
            }
            Ok(Pass { vs: v, ps: p.unwrap() })
        };
        let (piece, more) = match effect {
            Effect::Hole => (pass(Some(shader!("hole.vs")), shader!("hole"))?, vec![pass(None, shader!("lens"))?]),
            Effect::Dust => (pass(Some(shader!("piece.vs")), shader!("piece"))?, vec![]),
            Effect::Sword => (
                pass(Some(shader!("piece.vs")), shader!("piece"))?,
                vec![pass(None, shader!("light"))?, pass(Some(shader!("spark.vs")), shader!("spark"))?, pass(None, shader!("over"))?],
            ),
        };
        let mode = |to: D3D11_BLEND| -> Result<ID3D11BlendState> {
            let mut d = D3D11_BLEND_DESC::default();
            d.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
                BlendEnable: true.into(),
                SrcBlend: D3D11_BLEND_ONE,
                DestBlend: to,
                BlendOp: D3D11_BLEND_OP_ADD,
                SrcBlendAlpha: D3D11_BLEND_ONE,
                DestBlendAlpha: to,
                BlendOpAlpha: D3D11_BLEND_OP_ADD,
                RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
            };
            let mut b = None;
            unsafe { gpu.device.CreateBlendState(&d, Some(&mut b))? };
            Ok(b.unwrap())
        };
        let mut raster = None;
        let rd = D3D11_RASTERIZER_DESC { FillMode: D3D11_FILL_SOLID, CullMode: D3D11_CULL_NONE, DepthClipEnable: true.into(), MultisampleEnable: true.into(), ..Default::default() };
        let mut constants = None;
        let cd = D3D11_BUFFER_DESC { ByteWidth: size_of::<Frame>() as u32, Usage: D3D11_USAGE_DEFAULT, BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32, ..Default::default() };
        let mut fine = None;
        let fd = D3D11_TEXTURE2D_DESC {
            Width: screen.w,
            Height: screen.h,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: if effect == Effect::Sword { 4 } else { 1 }, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
            ..Default::default()
        };
        unsafe {
            gpu.device.CreateRasterizerState(&rd, Some(&mut raster))?;
            gpu.device.CreateBuffer(&cd, None, Some(&mut constants))?;
            gpu.device.CreateTexture2D(&fd, None, Some(&mut fine))?;
        }
        Ok(Player {
            effect,
            w,
            h,
            cap: gpu.srv(&cap.tex)?,
            wall: wall.and_then(|t| {
                // A copy: the wallpaper keeps moving underneath.
                let (w, h) = Gpu::size(t);
                let mine = gpu.texture(w, h, false).ok()?;
                unsafe { gpu.ctx.CopySubresourceRegion(&mine, 0, 0, 0, 0, t, 0, None) };
                gpu.srv(&mine).ok()
            }),
            gone,
            count: cells.len() as u32,
            cells: Self::buffer(gpu, &cells)?,
            groups,
            hole,
            constants: constants.unwrap(),
            over: mode(D3D11_BLEND_INV_SRC_ALPHA)?,
            add: mode(D3D11_BLEND_ONE)?,
            raster: raster.unwrap(),
            fine: fine.unwrap(),
            scene: gpu.texture(screen.w, screen.h, false)?,
            out: Image::wrap(gpu, gpu.texture(screen.w, screen.h, false)?)?,
            piece,
            more,
            gpu: gpu.clone(),
        })
    }

    fn buffer(gpu: &Gpu, cells: &[Cell16]) -> Result<ID3D11ShaderResourceView> {
        let d = D3D11_BUFFER_DESC {
            ByteWidth: size_of_val(cells) as u32,
            Usage: D3D11_USAGE_IMMUTABLE,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            MiscFlags: D3D11_RESOURCE_MISC_BUFFER_STRUCTURED.0 as u32,
            StructureByteStride: size_of::<Cell16>() as u32,
            ..Default::default()
        };
        let data = D3D11_SUBRESOURCE_DATA { pSysMem: cells.as_ptr() as _, ..Default::default() };
        let (mut b, mut v) = (None, None);
        unsafe {
            gpu.device.CreateBuffer(&d, Some(&data), Some(&mut b))?;
            gpu.device.CreateShaderResourceView(&b.unwrap(), None, Some(&mut v))?;
        }
        Ok(v.unwrap())
    }

    /// When each place of the desktop loses what covered it (65535 = 20 s).
    fn gone(gpu: &Gpu, w: u32, h: u32, layers: &[Layer], when: &[(f32, f32)], pad: f32) -> Result<ID3D11ShaderResourceView> {
        let mut px = vec![u16::MAX; (w * h) as usize];
        let mut order: Vec<usize> = (0..layers.len()).collect();
        order.sort_by(|a, b| when[*b].0.total_cmp(&when[*a].0));
        for i in order {
            let p = if layers[i].what == What::Window { pad } else { 0.0 };
            let r = layers[i].r.inset(-p);
            let v = ((when[i].0 - 0.4).max(0.0) / 20.0 * 65535.0) as u16;
            let (x0, x1) = (r.x.clamp(0.0, w as f32) as usize, r.right().clamp(0.0, w as f32) as usize);
            for y in r.y.clamp(0.0, h as f32) as usize..r.bottom().clamp(0.0, h as f32) as usize {
                px[y * w as usize + x0..y * w as usize + x1].fill(v);
            }
        }
        let d = D3D11_TEXTURE2D_DESC {
            Width: w,
            Height: h,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_R16_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_IMMUTABLE,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            ..Default::default()
        };
        let data = D3D11_SUBRESOURCE_DATA { pSysMem: px.as_ptr() as _, SysMemPitch: w * 2, ..Default::default() };
        let mut t = None;
        unsafe { gpu.device.CreateTexture2D(&d, Some(&data), Some(&mut t))? };
        gpu.srv(&t.unwrap())
    }

    /// Seconds it lasts.
    pub fn length(&self) -> f32 {
        match self.effect {
            Effect::Sword => 5.0,
            Effect::Dust => 6.1,
            Effect::Hole => self.hole.1 + 2.55,
        }
    }

    fn radius(&self, t: f32) -> f32 {
        let (s, (b, e)) = (self.h / 1080.0, self.hole);
        let max = self.w.hypot(self.h) / 2.0 * 1.04 * 1.08;
        if t < 0.45 {
            0.0
        } else if t < 1.15 {
            18.0 * s * smooth(0.45, 1.15, t)
        } else if t < b {
            s * (18.0 + 34.0 * ((t - 1.15) / (b - 1.15).max(0.5)).min(1.0))
        } else if t < e - 0.3 {
            52.0 * s + (max - 52.0 * s) * ((t - b) / (e - 0.3 - b)).powf(2.3)
        } else {
            max
        }
    }

    /// Paints the instant `t` into `out`.
    pub fn draw(&self, t: f32) -> Result<()> {
        let g = &self.gpu;
        let s = self.h / 1080.0;
        let maxr = self.w.hypot(self.h) / 2.0 * 1.04;
        let mut f = Frame { res: [self.w, self.h], mid: [self.w / 2.0, self.h / 2.0], t, s, maxr, ret: -1.0, glow: 1.0, has_wall: self.wall.is_some() as u8 as f32, ..Default::default() };
        let out = g.rtv(&self.out.tex)?;
        let views = [Some(self.cap.clone()), Some(self.wall.clone().unwrap_or_else(|| self.cap.clone())), None, self.gone.clone()];
        let c = &g.ctx;
        unsafe {
            c.IASetInputLayout(None);
            c.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            c.RSSetState(&self.raster);
            c.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: self.w, Height: self.h, MaxDepth: 1.0, ..Default::default() }]));
            c.VSSetConstantBuffers(0, Some(&[Some(self.constants.clone())]));
            c.PSSetConstantBuffers(0, Some(&[Some(self.constants.clone())]));
            c.PSSetSamplers(0, Some(&[Some(g.sampler.clone())]));
            c.VSSetShaderResources(0, Some(&[Some(self.cells.clone())]));
            c.PSSetShaderResources(0, Some(&views));
        }
        let set = |f: &Frame| unsafe { c.UpdateSubresource(&self.constants, 0, None, f as *const _ as _, 0, 0) };
        let run = |p: &Pass, blend: Option<&ID3D11BlendState>, vertices: u32, copies: u32| unsafe {
            c.OMSetBlendState(blend, None, u32::MAX);
            c.VSSetShader(p.vs.as_ref().unwrap_or(g.quad()), None);
            c.PSSetShader(&p.ps, None);
            c.DrawInstanced(vertices, copies, 0, 0);
        };
        match self.effect {
            Effect::Sword | Effect::Dust => unsafe {
                let mut target = None;
                g.device.CreateRenderTargetView(&self.fine, None, Some(&mut target))?;
                c.OMSetRenderTargets(Some(&[target.clone()]), None);
                c.ClearRenderTargetView(target.as_ref().unwrap(), &[0.0, 0.0, 0.0, 1.0]);
                if self.effect == Effect::Sword {
                    let strokes = |k: f32, a: f32| STROKES.iter().map(|s| hit(t, *s, k) * a).sum::<f32>();
                    f.flash = strokes(16.0, 0.3) + hit(t, STROKES[3], 16.0) * 0.25 + hit(t, T0, 7.0) * 1.1 + hit(t, T2, 6.0) * 0.12;
                    f.ab = strokes(10.0, 0.012) + hit(t, T0, 5.0) * 0.02;
                    f.dim = (t / 0.35).min(1.0) * (1.0 - smooth(T0, T0 + 0.2, t));
                    f.glow = 0.9 + if (STROKES[3]..T0).contains(&t) { 2.2 * smooth(STROKES[3], T0, t) * (0.85 + 0.15 * (t * 40.0).sin()) } else { 0.0 };
                    f.light = match t {
                        _ if t < STROKES[0] => 0.0,
                        ..T0 => 0.35 + smooth(STROKES[0], T0, t),
                        T0..T2 => 1.35 * (1.0 - 0.35 * smooth(T0, T1, t)),
                        _ => 0.0,
                    };
                    f.glint = smooth(0.0, STROKES[0], t) * (1.0 - smooth(STROKES[3], T0, t));
                    set(&f);
                    run(&self.more[0], None, 3, 1);
                    run(&self.piece, Some(&self.over), 6, self.count);
                    run(&self.more[1], Some(&self.add), 5000 * 6, 1);
                    // Strokes and flashes on top; the vignette darkens through alpha.
                    run(&self.more[2], Some(&self.over), 3, 1);
                } else {
                    f.mode = 2.0;
                    f.t = dust_time(t);
                    set(&f);
                    run(&self.piece, Some(&self.over), 6, self.count);
                }
                c.OMSetRenderTargets(None, None);
                if self.effect == Effect::Sword {
                    c.ResolveSubresource(&self.out.tex, 0, &self.fine, 0, DXGI_FORMAT_B8G8R8A8_UNORM);
                } else {
                    c.CopyResource(&self.out.tex, &self.fine);
                }
            },
            Effect::Hole => unsafe {
                let (from, end) = self.hole;
                let scene = g.rtv(&self.scene)?;
                f.t = t.min(end);
                f.r = self.radius(f.t);
                c.OMSetRenderTargets(Some(&[Some(scene.clone())]), None);
                c.ClearRenderTargetView(&scene, &[0.0; 4]);
                // After the flash only the wave is seen.
                if t < end + 1.15 {
                    for l in &self.groups {
                        (f.kind, f.mask, f.first) = (l.kind, l.mask as u8 as f32, l.first as f32);
                        set(&f);
                        c.PSSetShaderResources(2, Some(&[l.own.clone()]));
                        run(&self.piece, Some(&self.over), 6, l.count);
                    }
                }
                // Through the lens.
                f.t = t;
                f.disk = smooth(0.45, 1.3, t) * (1.0 + 0.5 * smooth(from, end, t)) * (1.0 - smooth(0.3 * maxr, 0.8 * maxr, f.r)) * (1.0 - smooth(end + 0.1, end + 0.8, t));
                if t > end + 0.8 {
                    f.r = 0.0;
                }
                f.stars = 0.8 * (1.0 - smooth(end - 0.6, end, t));
                f.ret = if t < end + 1.15 { -1.0 } else { ((t - end - 1.15) / 1.3).min(1.0) };
                // The end: a point of light in the dark, a flash, the wave.
                let dawn = |a: f32| if (end + a..end + 1.15).contains(&t) { smooth(end + a, end + 1.15, t) } else { 0.0 };
                f.flash = hit(t, 0.42, 9.0) * 0.5 + dawn(1.0) * 1.5 + hit(t, end + 1.15, 7.0) * 1.5;
                f.spark = if t < 1.0 { (1.0 - smooth(0.0, 0.25, (t - 0.38).abs() - 0.05)) * 1.4 } else { 0.0 } + dawn(0.7) * 3.0;
                set(&f);
                c.OMSetRenderTargets(Some(&[Some(out)]), None);
                c.PSSetShaderResources(0, Some(&[g.srv(&self.scene).ok(), Some(self.cap.clone())]));
                run(&self.more[0], None, 3, 1);
            },
        }
        unsafe {
            c.OMSetRenderTargets(None, None);
            c.PSSetShaderResources(0, Some(&[None, None, None, None]));
            c.VSSetShaderResources(0, Some(&[None]));
            c.OMSetBlendState(None, None, u32::MAX);
            c.RSSetState(None);
        }
        Ok(())
    }
}

// ---------- What is on the screen ----------

/// A piece of the screen as it is seen now.
pub fn screen(r: Rect) -> Option<Pixels> {
    let dc = unsafe { GetDC(None) };
    let p = copy(r.w as i32, r.h as i32, |to| unsafe { BitBlt(to, 0, 0, r.w as i32, r.h as i32, Some(dc), r.x as i32, r.y as i32, SRCCOPY).is_ok() });
    unsafe { ReleaseDC(None, dc) };
    p
}

fn copy(w: i32, h: i32, f: impl FnOnce(HDC) -> bool) -> Option<Pixels> {
    unsafe {
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let b = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(dc, b.into());
        let ok = f(dc);
        SelectObject(dc, old);
        let p = ok.then(|| crate::apps::pixels(b)).flatten().map(|mut p| {
            p.data.as_chunks_mut::<4>().0.iter_mut().for_each(|q| q[3] = 255);
            p
        });
        let _ = DeleteObject(b.into());
        let _ = DeleteDC(dc);
        ReleaseDC(None, screen);
        p
    }
}

/// The windows from front to back, each drawn alone, and the desktop's icons.
fn others(s: Rect) -> Vec<Layer> {
    let mut v = vec![];
    for h in wins::visible() {
        let r = wins::frame(h).and(s);
        if r.w < 40.0 || r.h < 24.0 {
            continue;
        }
        // Beyond twelve nobody can tell them apart.
        let pic = (v.len() < 12).then(|| crate::preview::window(h, r)).flatten();
        // Some programs draw nothing elsewhere: then the piece of the screen is used.
        let pic = pic.filter(|p| p.data.as_chunks::<4>().0.iter().step_by((p.data.len() / 4 / 64).max(1)).filter(|q| q[0] as u32 + q[1] as u32 + q[2] as u32 > 12).count() > 6);
        v.push(Layer { what: What::Window, r: rect(r.x - s.x, r.y - s.y, r.w, r.h), pic });
    }
    let icons: Vec<Layer> = icons().into_iter().map(|r| Layer { what: What::Icon, r: rect(r.x - s.x, r.y - s.y, r.w, r.h), pic: None }).filter(|i| s.contains(i.r.cx() + s.x, i.r.cy() + s.y) && !v.iter().any(|w| w.r.contains(i.r.cx(), i.r.cy()))).collect();
    v.extend(icons);
    v
}

/// The icons on the desktop, asked the way a screen reader does.
pub fn icons() -> Vec<Rect> {
    use windows::Win32::System::Com::*;
    use windows::Win32::UI::Accessibility::*;
    let list = wins::all().into_iter().find_map(|h| unsafe {
        let v = FindWindowExW(Some(h), None, w!("SHELLDLL_DefView"), None).ok()?;
        FindWindowExW(Some(v), None, w!("SysListView32"), None).ok().filter(|l| IsWindowVisible(*l).as_bool())
    });
    let Some(list) = list else { return vec![] };
    let ask = || -> Result<Vec<Rect>> {
        unsafe {
            let ui: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
            let c = ui.CreateCacheRequest()?;
            c.AddProperty(UIA_BoundingRectanglePropertyId)?;
            c.SetTreeScope(TreeScope(TreeScope_Element.0 | TreeScope_Children.0))?;
            let all = ui.ElementFromHandleBuildCache(list, &c)?.GetCachedChildren()?;
            (0..all.Length()?.min(80)).map(|i| Ok(monitors::from_win(&all.GetElement(i)?.CachedBoundingRectangle()?))).collect()
        }
    };
    ask().unwrap_or_default().into_iter().filter(|r| r.w > 4.0 && r.h > 4.0).collect()
}

// ---------- Playing it ----------

struct Host {
    player: Player,
    start: Cell<Option<Instant>>,
}

impl View for Host {
    fn paint(&mut self, ui: &mut Ui, _: &Window) {
        let shown = self.start.get();
        let t = shown.map_or(0.0, |s| s.elapsed().as_secs_f32());
        let end = t >= self.player.length();
        // A click ends it.
        let a = ui.area(ui::id("fx"), ui.c.bounds());
        let ok = self.player.draw(if end { 0.0 } else { t }).is_ok();
        ui.c.image(&self.player.out, ui.c.bounds(), 1.0);
        if end || !ok || a.clicked {
            window::timer(if end { 30 } else { 0 }, false, close);
        } else if shown.is_some() {
            ui.animate();
        }
    }
}

thread_local! {
    static LIVE: RefCell<Option<Rc<Window>>> = const { RefCell::new(None) };
    static BUSY: Cell<bool> = const { Cell::new(false) };
}

fn close() {
    if let Some(w) = LIVE.with(|l| l.borrow_mut().take()) {
        w.destroy();
    }
}

pub fn play(effect: Effect) {
    if BUSY.get() || LIVE.with(|l| l.borrow().is_some()) {
        return;
    }
    let Some(m) = monitors::all().into_iter().find(|m| m.primary) else { return };
    BUSY.set(true);
    // Our own things, in screen pixels: the bars, the island and the widgets.
    let own: Vec<Layer> = if effect == Effect::Hole {
        window::shapes()
            .into_iter()
            .map(|r| Layer { what: if r.y < m.rect.y + 2.0 || r.bottom() > m.rect.bottom() - 90.0 { What::Bar } else { What::Widget }, r: rect(r.x - m.rect.x, r.y - m.rect.y, r.w, r.h), pic: None })
            .filter(|l| l.r.w > 8.0 && l.r.h > 8.0 && l.r.w * l.r.h < m.rect.w * m.rect.h / 3.0)
            .collect()
    } else {
        vec![]
    };
    crate::sys::spawn(move || {
        let shot = screen(m.rect);
        let mut layers = if effect == Effect::Hole { others(m.rect) } else { vec![] };
        let covered: Vec<Rect> = layers.iter().filter(|l| l.what == What::Window).map(|l| l.r).collect();
        layers.extend(own.into_iter().filter(|l| l.what == What::Bar || !covered.iter().any(|w| w.contains(l.r.cx(), l.r.cy()))));
        post(move || {
            BUSY.set(false);
            let go = || -> Option<()> {
                let shot = shot?;
                let gpu = crate::gpu();
                let wall = crate::walls::get().and_then(|w| w.picture_at(&m));
                let player = Player::new(&gpu, effect, &shot, wall.as_ref(), layers).map_err(|e| crate::log(&format!("animación: {e}"))).ok()?;
                let kind = Kind::Overlay { topmost: true, activate: false, click_through: false };
                let host = Box::new(Host { player, start: Cell::new(None) });
                let win = Window::new(&gpu, "Animación de Velvet", kind, m.rect, host).ok()?;
                // The first frame is the screen itself, so nothing is noticed until it breaks.
                win.show(false);
                win.with_view(|v| unsafe { &*(v as *mut dyn View as *const Host) }.start.set(Some(Instant::now())));
                win.redraw();
                LIVE.with(|l| *l.borrow_mut() = Some(win));
                // Never leave the screen covered.
                window::timer(20_000, false, close);
                Some(())
            };
            go();
        });
    });
}

#[test]
fn things_fall_nearest_first_and_the_wallpaper_last() {
    let l = |what, x: f32| Layer { what, r: rect(x, 500.0, 40.0, 40.0), pic: None };
    let all = [l(What::Bar, 900.0), l(What::Icon, 0.0), l(What::Icon, 900.0), l(What::Window, 100.0)];
    let (when, end) = schedule(&all, 960.0, 540.0);
    assert!(when[2].0 < when[1].0 && when[1].0 < when[3].0 && when[3].0 < when[0].0 && when[0].0 < end);
    let s = shards(1920.0, 1080.0);
    assert!(s.len() > 1000 && s.iter().flatten().all(|v| v.is_finite()));
}
