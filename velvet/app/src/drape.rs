//! The velvet of the welcome: a sheet laid over raised letters, its camera and its light. The shape the letters leave
//! on it is worked out once, as a sheet that hangs between what holds it up.
use std::rc::Rc;
use std::time::Instant;
use velvet_gfx::windows::Win32::Graphics::Direct3D11::*;
use velvet_gfx::windows::Win32::Graphics::Dxgi::Common::*;
use velvet_gfx::{Align, Canvas, Color, Font, Gpu, Image, Rect, Result, Shader, VAlign, image, rect, shader};

/// Cells of the sheet, and how many stand for the height of the window.
const GRID: (usize, usize) = (900, 380);
const PER: f32 = 560.0;

/// Everything that moves, in heights of the window around its centre.
#[derive(Clone, Copy)]
pub struct Shot {
    pub centre: (f32, f32),
    /// 1 = the whole window; less is closer.
    pub zoom: f32,
    pub tilt: f32,
    pub roll: f32,
    /// How far the letters push the sheet up.
    pub relief: f32,
    /// The pull gathering folds, and the sheet leaving (0..1).
    pub tense: f32,
    pub pull: f32,
    pub light: f32,
    /// Where the main light comes from, in turns, and how high.
    pub from: f32,
    pub high: f32,
    /// A bright line that crosses the letters, from -1 to 1.
    pub glint: f32,
}

pub struct Drape {
    gpu: Rc<Gpu>,
    shader: Shader,
    /// Makes the map of heights the other reads.
    map: Shader,
    relief: ID3D11ShaderResourceView,
    size: (u32, u32),
    target: Option<Target>,
    /// Share of the pixels worked out, and when the last picture was made: a slow card gets fewer.
    fine: f32,
    last: Option<Instant>,
    slow: u32,
}

struct Target {
    view: ID3D11RenderTargetView,
    image: Image,
    front: Map,
    sheet: Map,
    wide: (u32, u32),
}

type Map = (ID3D11RenderTargetView, ID3D11ShaderResourceView);

/// Where the sheet rests on `w`×`h` cells of things up to 1 high.
fn hang(held: &[f32], w: usize, h: usize) -> Vec<f32> {
    let mut s = held.to_vec();
    // Over-relaxed: each cell goes past the middle of its neighbours, so far cells hear of each other sooner.
    for _ in 0..200 {
        for odd in 0..2 {
            for y in 1..h - 1 {
                for x in (1 + (y + odd) % 2..w - 1).step_by(2) {
                    let i = y * w + x;
                    let rest = (s[i - 1] + s[i + 1] + s[i - w] + s[i + w]) * 0.25 - 0.00062;
                    s[i] = (s[i] + 1.72 * (rest - s[i])).max(held[i]).max(0.0);
                }
            }
        }
    }
    s
}

/// Three box blurs are nearly a Gaussian one.
fn soften(s: &mut Vec<f32>, w: usize, h: usize, r: usize) {
    for _ in 0..3 {
        for (n, m, step, line) in [(h, w, 1, w), (w, h, w, 1)] {
            let mut out = vec![0.0; s.len()];
            for a in 0..n {
                let at = |b: usize| a * line + b.min(m - 1) * step;
                let mut sum: f32 = (0..=2 * r).map(|b| s[at(b.saturating_sub(r))]).sum();
                for b in 0..m {
                    out[at(b)] = sum / (2 * r + 1) as f32;
                    sum += s[at(b + r + 1)] - s[at(b.saturating_sub(r))];
                }
            }
            *s = out;
        }
    }
}

/// The name as it is written in a window `h` high: also used for the letters that were under the sheet.
pub fn font(h: f32) -> Font {
    Font::new(crate::kit::DISPLAY, h * 0.345, 780).track(-18.0)
}

impl Drape {
    pub fn new(gpu: &Rc<Gpu>, word: &str) -> Result<Drape> {
        let (w, h) = GRID;
        let pic = Canvas::offscreen(gpu, w as f32, h as f32, 1.0, Color::BLACK, |c| {
            c.text(word, c.bounds(), &font(PER), Color::WHITE, Align::Center, VAlign::Middle)
        })?;
        let px = image::read(gpu, &pic.tex)?;
        let flat: Vec<f32> = px.data.as_chunks::<4>().0.iter().map(|p| p[1] as f32 / 255.0).collect();
        // Rounded strokes, so that the light turns on them.
        let mut round = flat.clone();
        soften(&mut round, w, h, 7);
        let held: Vec<f32> = flat.iter().zip(&round).map(|(f, r)| f * (0.55 + 0.45 * r)).collect();
        let mut s = hang(&held, w, h);
        soften(&mut s, w, h, 3);
        let data: Vec<[u16; 2]> = {
            let mut wide = s.clone();
            soften(&mut wide, w, h, 16);
            s.iter().zip(&wide).map(|(a, b)| [half(*a), half(*b)]).collect()
        };
        let desc = D3D11_TEXTURE2D_DESC {
            Width: w as u32,
            Height: h as u32,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_R16G16_FLOAT,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_IMMUTABLE,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            ..Default::default()
        };
        let first = D3D11_SUBRESOURCE_DATA { pSysMem: data.as_ptr() as _, SysMemPitch: w as u32 * 4, SysMemSlicePitch: 0 };
        let mut t = None;
        unsafe { gpu.device.CreateTexture2D(&desc, Some(&first), Some(&mut t))? };
        Ok(Drape { gpu: gpu.clone(), shader: Shader::new(gpu, shader!("velvet"), 24)?, map: Shader::new(gpu, shader!("folds"), 24)?, relief: gpu.srv(&t.unwrap())?, size: (0, 0), target: None, fine: 0.85, last: None, slow: 0 })
    }

    /// Sixteen bits: with eight the light would show the steps.
    fn heights(&self, size: (u32, u32)) -> Result<Map> {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: size.0,
            Height: size.1,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_R16G16_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_SHADER_RESOURCE.0 | D3D11_BIND_RENDER_TARGET.0) as u32,
            ..Default::default()
        };
        let (mut t, mut v) = (None, None);
        unsafe {
            self.gpu.device.CreateTexture2D(&desc, None, Some(&mut t))?;
            self.gpu.device.CreateRenderTargetView(t.as_ref().unwrap(), None, Some(&mut v))?;
        }
        Ok((v.unwrap(), self.gpu.srv(&t.unwrap())?))
    }

    /// Over the whole window; `time` keeps the folds alive.
    pub fn paint(&mut self, c: &Canvas, time: f32, s: &Shot) {
        let all = c.bounds();
        // Close and far, soft cloth does not need every pixel.
        let now = Instant::now();
        let took = self.last.replace(now).map_or(0.0, |l| (now - l).as_secs_f32());
        self.slow = if (0.024..0.25).contains(&took) { self.slow + 1 } else { 0 };
        if self.slow >= 4 && self.fine > 0.45 && !velvet_shell::desk::DETACHED.load(std::sync::atomic::Ordering::Relaxed) {
            (self.fine, self.slow) = (self.fine * 0.8, 0);
        }
        let k = c.scale * self.fine;
        let size = ((all.w * k) as u32, (all.h * k) as u32);
        if self.size != size {
            self.size = size;
            let made = || -> Result<_> {
                let t = self.gpu.texture(size.0, size.1, false)?;
                let wide = (1600, (1600.0 * all.h / all.w) as u32);
                Ok(Target { view: self.gpu.rtv(&t)?, image: Image::wrap(&self.gpu, t)?, front: self.heights(size)?, sheet: self.heights(wide)?, wide })
            };
            self.target = made().ok();
        }
        let Some(t) = &self.target else { return };
        let (w, h) = (size.0 as f32, size.1 as f32);
        // From the side the map is of the whole sheet; from the front, of what is seen, dot by dot.
        let (area, dots) = if s.tilt > 0.02 { ((0.0, 0.0, 1.1), t.wide) } else { ((s.centre.0, s.centre.1, s.zoom), size) };
        let k = |centre: (f32, f32), zoom: f32| {
            [
                w, h, time, w / h, centre.0, centre.1, zoom, s.roll, s.tilt, s.relief, s.tense, s.pull, s.light, s.from, s.high, s.glint,
                GRID.0 as f32 / PER, GRID.1 as f32 / PER, dots.0 as f32, dots.1 as f32, area.0, area.1, area.2,
            ]
        };
        let (map, seen) = if s.tilt > 0.02 { &t.sheet } else { &t.front };
        self.map.draw(map, dots.0, dots.1, &k((area.0, area.1), area.2), &[Some(self.relief.clone())]);
        self.shader.draw(&t.view, size.0, size.1, &k(s.centre, s.zoom), &[None, Some(seen.clone())]);
        c.image(&t.image, all, 1.0);
    }
}

/// Where the letters stand in the window.
pub fn place(all: Rect) -> Rect {
    let (w, h) = (GRID.0 as f32 / PER * all.h, GRID.1 as f32 / PER * all.h);
    rect(all.cx() - w / 2.0, all.cy() - h / 2.0, w, h)
}

/// A number from 0 to 4 as a half float.
fn half(v: f32) -> u16 {
    let b = v.max(0.0).to_bits();
    let e = (b >> 23) as i32 - 112;
    if e <= 0 { 0 } else { ((e as u32) << 10 | (b >> 13) & 0x3FF) as u16 }
}

#[test]
fn the_sheet_hangs_from_what_holds_it() {
    let (w, h) = (60, 30);
    let mut held = vec![0.0; w * h];
    (10..20).for_each(|y| held[y * w + 20] = 1.0);
    let s = hang(&held, w, h);
    assert!(s.iter().zip(&held).all(|(s, h)| s >= h));
    assert!(s[15 * w + 22] < 1.0 && s[15 * w + 22] > s[15 * w + 26]);
    assert_eq!((half(1.0), half(0.5), half(0.0)), (0x3C00, 0x3800, 0));
}
