//! Liquid glass over a picture of what is behind: the wallpaper Velvet itself draws or, over a program, its window.
//! Nothing to do while that picture stays still.
//!
//! The materials and the shader are a port of liquid-rust (MIT, see licenses/TERCEROS.txt).
use crate::{Color, Gpu, Image, Rect, Result, Shader};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tone {
    pub lift: f32,
    pub luminance: f32,
    pub luminance_mix: f32,
    pub lighten: f32,
    pub darken_to: f32,
    pub darken: f32,
}

/// Lengths in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassStyle {
    pub refraction: f32,
    pub depth: f32,
    pub dispersion: f32,
    pub frost: f32,
    pub splay: f32,
    pub specular: f32,
    pub rim: f32,
    pub rim_shade: f32,
    pub hairline: f32,
    pub edge: f32,
    /// Offset down, blur, opacity.
    pub shadow: (f32, f32, f32),
    pub light: Tone,
    pub dark: Tone,
    /// Colour of the glass; its alpha is how much.
    pub tint: Color,
    pub dim: f32,
    /// Not a piece of glass but a blur without edges: how wide it fades on the left, top, right and bottom.
    pub veil: [f32; 4],
    /// Which face it shows: None picks it from what is behind.
    pub face: Option<Face>,
    /// Lit from inside while pressed, 0..1.
    pub press: f32,
    /// Small shapes of one group join with a liquid neck closer than half of this.
    pub merge: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Face {
    Light,
    Dark,
}

const PLAIN: Tone = Tone { lift: 0.0, luminance: 0.0, luminance_mix: 0.0, lighten: 0.0, darken_to: 1.0, darken: 0.0 };

impl GlassStyle {
    /// Frosted glass for bars, panels and menus.
    pub const REGULAR: GlassStyle = GlassStyle {
        refraction: 0.7,
        depth: 30.0,
        dispersion: 0.2,
        frost: 10.0,
        splay: 0.2,
        specular: 0.3,
        rim: 0.157,
        rim_shade: 0.05,
        hairline: 0.0,
        edge: 0.2,
        shadow: (8.0, 15.0, 0.10),
        light: Tone { lift: 0.0, luminance: 0.92, luminance_mix: 0.3, lighten: 0.2, darken_to: 0.75, darken: 0.1 },
        dark: Tone { lift: 0.03, luminance: 0.25, luminance_mix: 0.2, lighten: 0.0, darken_to: 0.0, darken: 0.25 },
        tint: Color::CLEAR,
        dim: 0.0,
        veil: [0.0; 4],
        face: None,
        press: 0.0,
        merge: 0.0,
    };

    /// Almost pure lens.
    pub const CLEAR: GlassStyle = {
        let t = Tone { lift: 0.063, luminance: 1.0, luminance_mix: 0.04, ..PLAIN };
        GlassStyle { frost: 6.0, specular: 0.4, rim_shade: 0.098, light: t, dark: t, shadow: (8.0, 15.0, 0.06), ..Self::REGULAR }
    };

    /// For long thin things: the dock, a search field.
    pub const BAR: GlassStyle = {
        let t = Tone { lift: 0.0, luminance: 0.6, luminance_mix: 0.33, ..PLAIN };
        GlassStyle { frost: 3.0, specular: 0.2, rim_shade: 0.0, hairline: 0.157, light: t, dark: t, ..Self::CLEAR }
    };

    pub const fn tint(self, c: Color) -> GlassStyle {
        GlassStyle { tint: c, ..self }
    }

    pub const fn face(self, f: Face) -> GlassStyle {
        GlassStyle { face: Some(f), ..self }
    }

    pub const fn merge(self, k: f32) -> GlassStyle {
        GlassStyle { merge: k, ..self }
    }

    /// 0 a clear lens .. 0.5 as designed .. 1 nearly solid.
    pub fn solid(mut self, v: f32) -> GlassStyle {
        let to = |a: f32, b: f32, k: f32| a + (b - a) * k;
        let v = v.clamp(0.0, 1.0);
        if v < 0.5 {
            let k = v * 2.0;
            self.frost = to(self.frost * 0.15, self.frost, k.powf(1.5));
            for t in [&mut self.light, &mut self.dark] {
                // A trace of shade or light always stays, more on a panel than on a bar: its text has to read.
                let least = |a: f32| to(a * 0.14, a, k);
                (t.lift, t.luminance_mix, t.lighten, t.darken) = (t.lift * k, t.luminance_mix * k, least(t.lighten), least(t.darken));
            }
            self.shadow.2 *= 0.2 + 0.8 * k;
            (self.rim, self.rim_shade) = (self.rim * (0.15 + 0.85 * k), self.rim_shade * k);
        } else {
            let k = (v - 0.5) * 2.0;
            self.frost *= (0.8 * k).exp2();
            self.dark.darken_to = to(self.dark.darken_to, 0.11, k);
            self.dark.darken = to(self.dark.darken, 0.96, k);
            self.dark.luminance_mix = to(self.dark.luminance_mix, 0.7, k);
            self.light.lighten = to(self.light.lighten, 0.96, k);
            self.edge = (self.edge + 0.25 * k).min(1.0);
        }
        self
    }

    /// Coloured by the person: the more solid, the more of that colour.
    pub fn dye(self, c: Option<Color>, v: f32) -> GlassStyle {
        c.map_or(self, |c| self.tint(c.a(0.10 + 0.86 * v.clamp(0.0, 1.0))))
    }

    /// Bigger glass is thicker: more frost, a deeper shadow and a more opaque face.
    pub fn sized(mut self, min_side: f32) -> GlassStyle {
        let t = ((min_side - 44.0) / 276.0).clamp(0.0, 1.0);
        let t = t * t * (3.0 - 2.0 * t);
        self.frost *= 1.0 + 0.6 * t;
        self.depth *= 1.0 + 0.25 * t;
        self.specular -= 0.05 * t;
        self.shadow.1 += 33.0 * t;
        self.shadow.2 += 0.19 * t;
        self.light.lighten += 0.55 * t;
        self.light.luminance_mix += 0.15 * t;
        self.dark.darken += 0.27 * t;
        self
    }
}

/// One of the shapes of a piece of glass, in pixels of the backdrop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub rect: Rect,
    pub radius: f32,
}

pub const MAX_SHAPES: usize = 8;

pub struct GlassPass {
    down: Shader,
    glass: Shader,
}

impl GlassPass {
    pub fn new(gpu: &Rc<Gpu>) -> Result<GlassPass> {
        Ok(GlassPass { down: Shader::new(gpu, crate::shader!("down"), 2)?, glass: Shader::new(gpu, crate::shader!("glass"), 40 + MAX_SHAPES * 8)? })
    }
}

/// What is behind the glass: the wallpaper of one monitor and smaller and smaller blurred copies of it.
pub struct Backdrop {
    gpu: Rc<Gpu>,
    pass: Rc<GlassPass>,
    sharp: ID3D11ShaderResourceView,
    pyramid: ID3D11Texture2D,
    all: ID3D11ShaderResourceView,
    levels: Vec<(ID3D11ShaderResourceView, ID3D11RenderTargetView, u32, u32)>,
    size: (u32, u32),
    /// Brightness of the wallpaper on a small grid.
    luma: RefCell<(usize, usize, Vec<f32>)>,
    /// Different for every new frame of any backdrop, so cached glass knows it is out of date.
    pub version: Cell<u64>,
    /// Least frost of any glass over it: letters behind must not mix with the ones on the glass.
    pub haze: Cell<f32>,
}

impl Backdrop {
    pub fn new(gpu: &Rc<Gpu>, pass: &Rc<GlassPass>, tex: &ID3D11Texture2D) -> Result<Backdrop> {
        let size = Gpu::size(tex);
        let (w, h) = ((size.0 / 2).max(8), (size.1 / 2).max(8));
        let pyramid = gpu.texture(w, h, true)?;
        let all = gpu.srv(&pyramid)?;
        let count = (w.min(h).ilog2()).saturating_sub(2).clamp(1, 8);
        let mut levels = vec![];
        for i in 0..count {
            let mut srv = D3D11_SHADER_RESOURCE_VIEW_DESC {
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                ViewDimension: windows::Win32::Graphics::Direct3D::D3D11_SRV_DIMENSION_TEXTURE2D,
                ..Default::default()
            };
            srv.Anonymous.Texture2D = D3D11_TEX2D_SRV { MostDetailedMip: i, MipLevels: 1 };
            let mut rtv = D3D11_RENDER_TARGET_VIEW_DESC {
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                ViewDimension: D3D11_RTV_DIMENSION_TEXTURE2D,
                ..Default::default()
            };
            rtv.Anonymous.Texture2D = D3D11_TEX2D_RTV { MipSlice: i };
            let (mut s, mut r) = (None, None);
            unsafe {
                gpu.device.CreateShaderResourceView(&pyramid, Some(&srv), Some(&mut s))?;
                gpu.device.CreateRenderTargetView(&pyramid, Some(&rtv), Some(&mut r))?;
            }
            levels.push((s.unwrap(), r.unwrap(), (w >> i).max(1), (h >> i).max(1)));
        }
        let b = Backdrop {
            gpu: gpu.clone(),
            pass: pass.clone(),
            sharp: gpu.srv(tex)?,
            pyramid,
            all,
            levels,
            size,
            luma: Default::default(),
            version: Default::default(),
            haze: Default::default(),
        };
        b.refresh(true);
        Ok(b)
    }

    pub fn from_image(gpu: &Rc<Gpu>, pass: &Rc<GlassPass>, img: &Image) -> Result<Backdrop> {
        Self::new(gpu, pass, &img.tex)
    }

    /// The picture changed: blur it again. `measure` also reads its brightness back (slower: not on every video frame).
    pub fn refresh(&self, measure: bool) {
        let (mut src, mut sw, mut sh) = (&self.sharp, self.size.0, self.size.1);
        for (srv, rtv, w, h) in &self.levels {
            self.pass.down.draw(rtv, *w, *h, &[1.0 / sw as f32, 1.0 / sh as f32], &[Some(src.clone())]);
            (src, sw, sh) = (srv, *w, *h);
        }
        if measure {
            let _ = self.measure();
        }
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        self.version.set(NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
    }

    fn measure(&self) -> Result<()> {
        let i = self.levels.iter().position(|l| l.2 <= 64).unwrap_or(self.levels.len() - 1);
        let (w, h) = (self.levels[i].2, self.levels[i].3);
        let small = self.gpu.texture(w, h, false)?;
        unsafe { self.gpu.ctx.CopySubresourceRegion(&small, 0, 0, 0, 0, &self.pyramid, i as u32, None) };
        let px = crate::image::read(&self.gpu, &small)?;
        let v = px.data.as_chunks::<4>().0.iter().map(|p| (0.0722 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.2126 * p[2] as f32) / 255.0).collect();
        *self.luma.borrow_mut() = (w as usize, h as usize, v);
        Ok(())
    }

    /// Average brightness behind a box (pixels), 0..1.
    pub fn brightness(&self, r: Rect) -> f32 {
        let l = self.luma.borrow();
        let (w, h, v) = (l.0, l.1, &l.2);
        if v.is_empty() {
            return 0.3;
        }
        let at = |p: f32, full: u32, n: usize| ((p / full as f32 * n as f32) as isize).clamp(0, n as isize - 1) as usize;
        let (x0, x1) = (at(r.x, self.size.0, w), at(r.right(), self.size.0, w));
        let (y0, y1) = (at(r.y, self.size.1, h), at(r.bottom(), self.size.1, h));
        let (mut s, mut n) = (0.0, 0.0);
        for y in y0..=y1 {
            for x in x0..=x1 {
                s += v[y * w + x];
                n += 1.0;
            }
        }
        s / n
    }

    /// The face glass of this style shows there.
    pub fn face(&self, r: Rect, st: &GlassStyle) -> Face {
        st.face.unwrap_or_else(|| {
            // Coloured glass is as bright as its colour.
            let b = self.brightness(r);
            if b + (st.tint.luma() - b) * st.tint.a > 0.5 { Face::Light } else { Face::Dark }
        })
    }

    /// Glass made of `shapes` into a texture that covers `area`; both in pixels of the backdrop.
    pub fn render(&self, target: &ID3D11RenderTargetView, area: Rect, shapes: &[Shape], st: &GlassStyle, scale: f32) {
        let all = shapes.iter().skip(1).fold(shapes[0].rect, |a, s| a.union(&s.rect));
        let t = if self.face(all, st) == Face::Light { st.light } else { st.dark };
        let smallest = shapes.iter().map(|s| s.rect.w.min(s.rect.h)).fold(f32::MAX, f32::min);
        let lab = oklab(st.tint);
        let bright = self.brightness(all);
        let frost = if st.veil[0] > 0.0 { st.frost } else { misty(st.frost, self.haze.get()) };
        let mut c = vec![
            area.x, area.y, area.w, area.h, self.size.0 as f32, self.size.1 as f32, scale, self.levels.len() as f32,
            st.refraction, st.dispersion, frost * scale, (st.depth * scale).min(smallest / 2.0),
            st.splay, st.specular, st.rim, st.rim_shade, st.hairline, st.edge, st.dim, bright,
            st.shadow.0 * scale, st.shadow.1 * scale / 2.0, st.shadow.2, st.merge * scale,
            t.lift, t.luminance, t.luminance_mix, t.lighten, t.darken_to, t.darken, shapes.len().min(MAX_SHAPES) as f32, st.press * 0.22,
            lab[0], lab[1], lab[2], st.tint.a,
            st.veil[0] * scale, st.veil[1] * scale, st.veil[2] * scale, st.veil[3] * scale,
        ];
        let start = c.len();
        c.resize(start + MAX_SHAPES * 8, 0.0);
        for (i, s) in shapes.iter().take(MAX_SHAPES).enumerate() {
            let half = (s.rect.w / 2.0, s.rect.h / 2.0);
            c[start + i * 4..][..4].copy_from_slice(&[s.rect.cx() - area.x, s.rect.cy() - area.y, half.0, half.1]);
            let (r, n) = smooth_corner(s.radius, half.0.min(half.1));
            c[start + MAX_SHAPES * 4 + i * 4..][..2].copy_from_slice(&[r, n]);
        }
        let inputs = [Some(self.sharp.clone()), Some(self.all.clone())];
        self.pass.glass.draw(target, area.w.ceil() as u32, area.h.ceil() as u32, &c, &inputs);
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }
}

/// Over a program there is always some frost, but the clearer the glass the less: its opacity has to be noticed there too.
fn misty(frost: f32, haze: f32) -> f32 {
    frost.max(haze * 0.3 + frost * 0.7)
}

/// iOS-like corners (60 % smoothing) as a superellipse: extent along the edge and exponent.
fn smooth_corner(radius: f32, budget: f32) -> (f32, f32) {
    let r = radius.min(budget).max(0.0);
    if r <= 0.0 {
        return (0.0, 2.0);
    }
    let s = 0.6f32.min((budget / r - 1.0).max(0.0));
    (r * (1.0 + 0.42 * s + 0.18 * s * s), 2.0 + 0.95 * s + 0.6 * s * s)
}

fn oklab(c: Color) -> [f32; 3] {
    let lin = |c: f32| if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
    let (r, g, b) = (lin(c.r), lin(c.g), lin(c.b));
    let l = (0.41222146 * r + 0.53633255 * g + 0.051445995 * b).cbrt();
    let m = (0.2119035 * r + 0.6806995 * g + 0.10739696 * b).cbrt();
    let s = (0.08830246 * r + 0.28171885 * g + 0.6299787 * b).cbrt();
    [
        0.21045426 * l + 0.7936178 * m - 0.004072047 * s,
        1.9779985 * l - 2.4285922 * m + 0.4505937 * s,
        0.025904037 * l + 0.78277177 * m - 0.80867577 * s,
    ]
}

pub(crate) struct Panel {
    pub key: Vec<i32>,
    pub style: GlassStyle,
    pub version: u64,
    pub used: u64,
    pub target: ID3D11RenderTargetView,
    pub image: Image,
}

pub(crate) type Panels = RefCell<Vec<Panel>>;

#[test]
fn opacity_is_noticed_over_programs_too() {
    let at = |v: f32| misty(GlassStyle::REGULAR.solid(v).frost, 9.0);
    assert!(at(0.0) < 4.0 && at(0.15) > at(0.0) && at(0.5) > at(0.25) + 2.0 && at(1.0) == GlassStyle::REGULAR.solid(1.0).frost);
    assert_eq!(misty(0.8, 0.0), 0.8);
}

#[test]
fn opacity_goes_from_a_lens_to_a_wall() {
    let at = |v: f32| GlassStyle::REGULAR.sized(300.0).solid(v);
    let same = at(0.5);
    assert_eq!((same.frost, same.light, same.dark), { let g = GlassStyle::REGULAR.sized(300.0); (g.frost, g.light, g.dark) });
    assert!(at(0.0).frost < 3.0 && at(0.0).light.lighten < 0.2 && at(0.0).dark.darken < 0.2);
    assert!(at(1.0).light.lighten > 0.9 && at(1.0).dark.darken > 0.9);
    // Every step is seen: nothing stays still on the way.
    for i in 0..10 {
        let (a, b) = (at(i as f32 / 10.0), at((i + 1) as f32 / 10.0));
        assert!(b.frost > a.frost && b.light.lighten > a.light.lighten && b.dark.darken > a.dark.darken, "{i}");
    }
}
