use crate::glass::{Face, Panel, Panels, Shape};
use crate::{Backdrop, Color, GlassStyle, Gpu, Image, Rect, Result, rect};
use std::collections::HashMap;
use std::rc::Rc;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows_core::{HSTRING, Interface};
use windows_numerics::{Matrix3x2, Vector2};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum VAlign {
    Top,
    Middle,
    Bottom,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Font {
    pub family: &'static str,
    pub size: f32,
    pub weight: u16,
    pub italic: bool,
    /// Extra space between letters, in thousandths of the size.
    pub track: f32,
    /// Line height as a multiple of the size; 0 leaves the font's own.
    pub lead: f32,
    pub wrap: bool,
    /// Condensed (3), normal (5)... as in DirectWrite.
    pub stretch: u8,
}

/// The interface font.
pub const UI_FONT: &str = "Segoe UI Variable Text";
pub const ICON_FONT: &str = "Segoe Fluent Icons";

impl Font {
    pub const fn new(family: &'static str, size: f32, weight: u16) -> Font {
        Font { family, size, weight, italic: false, track: 0.0, lead: 0.0, wrap: false, stretch: 5 }
    }
    pub const fn ui(size: f32) -> Font {
        Font::new(UI_FONT, size, 400)
    }
    pub const fn bold(self) -> Font {
        Font { weight: 600, ..self }
    }
    pub const fn weight(self, weight: u16) -> Font {
        Font { weight, ..self }
    }
    pub const fn italic(self) -> Font {
        Font { italic: true, ..self }
    }
    pub const fn track(self, track: f32) -> Font {
        Font { track, ..self }
    }
    pub const fn lead(self, lead: f32) -> Font {
        Font { lead, ..self }
    }
    pub const fn wrap(self) -> Font {
        Font { wrap: true, ..self }
    }
    pub const fn stretch(self, stretch: u8) -> Font {
        Font { stretch, ..self }
    }
    pub const fn size(self, size: f32) -> Font {
        Font { size, ..self }
    }
}

/// What to fill with.
#[derive(Clone, Debug)]
pub enum Paint {
    Solid(Color),
    /// From one point to another.
    Linear((f32, f32), (f32, f32), Vec<(f32, Color)>),
    /// Centre and radii.
    Radial((f32, f32), (f32, f32), Vec<(f32, Color)>),
}

impl From<Color> for Paint {
    fn from(c: Color) -> Paint {
        Paint::Solid(c)
    }
}

impl Paint {
    pub fn down(r: Rect, a: Color, b: Color) -> Paint {
        Paint::Linear((r.x, r.y), (r.x, r.bottom()), vec![(0.0, a), (1.0, b)])
    }
    pub fn across(r: Rect, a: Color, b: Color) -> Paint {
        Paint::Linear((r.x, r.y), (r.right(), r.y), vec![(0.0, a), (1.0, b)])
    }
    pub fn diagonal(r: Rect, a: Color, b: Color) -> Paint {
        Paint::Linear((r.x, r.y), (r.right(), r.bottom()), vec![(0.0, a), (1.0, b)])
    }
}

type ShadowKey = (u32, u32, [u32; 4]);

/// One drawing surface. Units are logical pixels; `scale` is the monitor's.
pub struct Canvas {
    pub gpu: Rc<Gpu>,
    pub dc: ID2D1DeviceContext,
    brush: ID2D1SolidColorBrush,
    pub scale: f32,
    pub w: f32,
    pub h: f32,
    stack: Vec<Matrix3x2>,
    lists: Vec<(ID2D1CommandList, Option<ID2D1Image>)>,
    /// Which of the open clips are layers.
    turned: std::cell::RefCell<Vec<bool>>,
    now: Matrix3x2,
    shadows: HashMap<ShadowKey, ID2D1Bitmap1>,
    paths: HashMap<(usize, usize, bool), ID2D1PathGeometry1>,
    round: ID2D1StrokeStyle1,
    panels: Panels,
    frame: u64,
    /// Wallpaper behind this surface and where the surface's corner sits on it, in pixels.
    pub backdrop: Option<Rc<Backdrop>>,
    pub origin: (f32, f32),
    /// Where there was glass in the last whole frame, in pixels of the backdrop.
    pub glass_was: Option<Rect>,
    glass_now: Option<Rect>,
}

fn v(x: f32, y: f32) -> Vector2 {
    Vector2 { x, y }
}

fn rr(r: Rect, radius: f32) -> D2D1_ROUNDED_RECT {
    let k = radius.min(r.w / 2.0).min(r.h / 2.0).max(0.0);
    D2D1_ROUNDED_RECT { rect: r.into(), radiusX: k, radiusY: k }
}

impl Canvas {
    pub fn new(gpu: &Rc<Gpu>, scale: f32) -> Result<Canvas> {
        unsafe {
            let dc = gpu.d2d.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            dc.SetDpi(96.0 * scale, 96.0 * scale);
            dc.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let brush = dc.CreateSolidColorBrush(&Color::WHITE.into(), None)?;
            let props = D2D1_STROKE_STYLE_PROPERTIES1 {
                startCap: D2D1_CAP_STYLE_ROUND,
                endCap: D2D1_CAP_STYLE_ROUND,
                dashCap: D2D1_CAP_STYLE_ROUND,
                lineJoin: D2D1_LINE_JOIN_ROUND,
                miterLimit: 10.0,
                ..Default::default()
            };
            let round = gpu.factory.CreateStrokeStyle(&props, None)?;
            Ok(Canvas {
                gpu: gpu.clone(),
                dc,
                brush,
                scale,
                w: 0.0,
                h: 0.0,
                stack: vec![],
                lists: vec![],
                turned: Default::default(),
                now: Matrix3x2::identity(),
                shadows: Default::default(),
                paths: Default::default(),
                round,
                panels: Default::default(),
                frame: 0,
                backdrop: None,
                origin: (0.0, 0.0),
                glass_was: None,
                glass_now: None,
            })
        }
    }

    pub fn set_scale(&mut self, scale: f32) {
        self.scale = scale;
        unsafe { self.dc.SetDpi(96.0 * scale, 96.0 * scale) };
    }

    /// Nothing has been drawn on it before.
    pub fn is_first(&self) -> bool {
        self.frame <= 1
    }

    pub fn begin(&mut self, target: &ID3D11Texture2D, clear: Color) -> Result<()> {
        let (w, h) = Gpu::size(target);
        self.w = w as f32 / self.scale;
        self.h = h as f32 / self.scale;
        self.frame += 1;
        self.glass_was = self.glass_now.take();
        self.stack.clear();
        self.now = Matrix3x2::identity();
        unsafe {
            let bmp = self.gpu.bitmap(&self.dc, target, true, 96.0 * self.scale)?;
            self.dc.SetTarget(&bmp);
            self.dc.BeginDraw();
            self.dc.SetTransform(&self.now);
            self.dc.Clear(Some(&clear.into()));
        }
        Ok(())
    }

    pub fn end(&mut self) -> Result<()> {
        unsafe {
            let r = self.dc.EndDraw(None, None);
            self.dc.SetTarget(None);
            let f = self.frame;
            self.panels.borrow_mut().retain(|p| p.used + 2 > f);
            if self.shadows.len() > 64 {
                self.shadows.clear();
            }
            r
        }
    }

    pub fn bounds(&self) -> Rect {
        rect(0.0, 0.0, self.w, self.h)
    }

    // ---------- Transforms, clips, opacity ----------

    pub fn push(&mut self, m: Matrix3x2) {
        self.stack.push(self.now);
        self.now = m * self.now;
        unsafe { self.dc.SetTransform(&self.now) };
    }

    pub fn pop(&mut self) {
        self.now = self.stack.pop().unwrap_or(Matrix3x2::identity());
        unsafe { self.dc.SetTransform(&self.now) };
    }

    pub fn translate(&mut self, x: f32, y: f32) {
        self.push(Matrix3x2::translation(x, y));
    }

    /// Scales around a point.
    pub fn zoom(&mut self, k: f32, cx: f32, cy: f32) {
        self.push(Matrix3x2 { m11: k, m12: 0.0, m21: 0.0, m22: k, m31: cx - cx * k, m32: cy - cy * k });
    }

    /// Flattens towards a horizontal line.
    pub fn squash(&mut self, k: f32, y: f32) {
        self.push(Matrix3x2 { m11: 1.0, m12: 0.0, m21: 0.0, m22: k, m31: 0.0, m32: y - y * k });
    }

    /// Upside down, inside a height.
    pub fn flip(&mut self, h: f32) {
        self.push(Matrix3x2 { m11: 1.0, m12: 0.0, m21: 0.0, m22: -1.0, m31: 0.0, m32: h });
    }

    pub fn rotate(&mut self, degrees: f32, cx: f32, cy: f32) {
        self.push(Matrix3x2::rotation_around(degrees, v(cx, cy)));
    }

    pub fn clip(&self, r: Rect) {
        // Turned, a plain clip would only cut at the box around it.
        let turned = self.now.m12.abs() + self.now.m21.abs() > 1e-4;
        self.turned.borrow_mut().push(turned);
        if turned {
            self.layer_round(r, 0.0, 1.0);
        } else {
            unsafe { self.dc.PushAxisAlignedClip(&r.into(), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE) };
        }
    }

    pub fn unclip(&self) {
        if self.turned.borrow_mut().pop() == Some(true) {
            self.unlayer();
        } else {
            unsafe { self.dc.PopAxisAlignedClip() };
        }
    }

    /// Everything until `unlayer` is clipped to the shape and drawn with the given opacity.
    pub fn layer(&self, shape: Option<&ID2D1Geometry>, opacity: f32) {
        let mut p = D2D1_LAYER_PARAMETERS1 {
            contentBounds: rect(-1e6, -1e6, 2e6, 2e6).into(),
            geometricMask: std::mem::ManuallyDrop::new(shape.cloned()),
            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            maskTransform: Matrix3x2::identity(),
            opacity,
            opacityBrush: std::mem::ManuallyDrop::new(None),
            layerOptions: D2D1_LAYER_OPTIONS1_NONE,
        };
        unsafe {
            self.dc.PushLayer(&p, None);
            std::mem::ManuallyDrop::drop(&mut p.geometricMask);
        }
    }

    /// Fades whatever is drawn until `unlayer` with a brush: soft edges on lists and pictures.
    pub fn layer_mask(&self, mask: &Paint) {
        let Some(b) = self.make_brush(mask) else { return self.layer(None, 1.0) };
        let mut p = D2D1_LAYER_PARAMETERS1 {
            contentBounds: rect(-1e6, -1e6, 2e6, 2e6).into(),
            geometricMask: std::mem::ManuallyDrop::new(None),
            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            maskTransform: Matrix3x2::identity(),
            opacity: 1.0,
            opacityBrush: std::mem::ManuallyDrop::new(Some(b)),
            layerOptions: D2D1_LAYER_OPTIONS1_NONE,
        };
        unsafe {
            self.dc.PushLayer(&p, None);
            std::mem::ManuallyDrop::drop(&mut p.opacityBrush);
        }
    }

    pub fn layer_round(&self, r: Rect, radius: f32, opacity: f32) {
        let g = unsafe { self.gpu.factory.CreateRoundedRectangleGeometry(&rr(r, radius)) };
        self.layer(g.ok().and_then(|g| g.cast().ok()).as_ref(), opacity);
    }

    pub fn unlayer(&self) {
        unsafe { self.dc.PopLayer() };
    }

    // ---------- Shapes ----------

    fn make_brush(&self, p: &Paint) -> Option<ID2D1Brush> {
        unsafe {
            let stops = |s: &[(f32, Color)]| {
                let s: Vec<_> = s.iter().map(|(o, c)| D2D1_GRADIENT_STOP { position: *o, color: (*c).into() }).collect();
                (*self.dc).CreateGradientStopCollection(&s, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP).ok()
            };
            match p {
                Paint::Solid(c) => {
                    self.brush.SetColor(&(*c).into());
                    self.brush.cast().ok()
                }
                Paint::Linear(a, b, s) => {
                    let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: v(a.0, a.1), endPoint: v(b.0, b.1) };
                    self.dc.CreateLinearGradientBrush(&props, None, &stops(s)?).ok()?.cast().ok()
                }
                Paint::Radial(c, r, s) => {
                    let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                        center: v(c.0, c.1),
                        gradientOriginOffset: v(0.0, 0.0),
                        radiusX: r.0,
                        radiusY: r.1,
                    };
                    self.dc.CreateRadialGradientBrush(&props, None, &stops(s)?).ok()?.cast().ok()
                }
            }
        }
    }

    pub fn fill(&self, r: Rect, radius: f32, p: impl Into<Paint>) {
        let Some(b) = self.make_brush(&p.into()) else { return };
        unsafe {
            if radius <= 0.0 {
                self.dc.FillRectangle(&r.into(), &b);
            } else {
                self.dc.FillRoundedRectangle(&rr(r, radius), &b);
            }
        }
    }

    /// Outline drawn inside the box.
    pub fn stroke(&self, r: Rect, radius: f32, width: f32, p: impl Into<Paint>) {
        let Some(b) = self.make_brush(&p.into()) else { return };
        unsafe { self.dc.DrawRoundedRectangle(&rr(r.inset(width / 2.0), radius - width / 2.0), &b, width, None) };
    }

    pub fn circle(&self, cx: f32, cy: f32, radius: f32, p: impl Into<Paint>) {
        let Some(b) = self.make_brush(&p.into()) else { return };
        unsafe { self.dc.FillEllipse(&D2D1_ELLIPSE { point: v(cx, cy), radiusX: radius, radiusY: radius }, &b) };
    }

    pub fn ring(&self, cx: f32, cy: f32, radius: f32, width: f32, p: impl Into<Paint>) {
        let Some(b) = self.make_brush(&p.into()) else { return };
        unsafe { self.dc.DrawEllipse(&D2D1_ELLIPSE { point: v(cx, cy), radiusX: radius, radiusY: radius }, &b, width, None) };
    }

    pub fn line(&self, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, p: impl Into<Paint>) {
        let Some(b) = self.make_brush(&p.into()) else { return };
        unsafe { self.dc.DrawLine(v(x0, y0), v(x1, y1), &b, width, &self.round) };
    }

    /// Arc from `from` degrees (0 = up, clockwise), `sweep` degrees long.
    pub fn arc(&self, cx: f32, cy: f32, radius: f32, from: f32, sweep: f32, width: f32, p: impl Into<Paint>) {
        let sweep = sweep.clamp(-359.9, 359.9);
        if sweep.abs() < 0.05 {
            return;
        }
        let at = |d: f32| {
            let a = (d - 90.0).to_radians();
            (cx + radius * a.cos(), cy + radius * a.sin())
        };
        let ((x0, y0), (x1, y1)) = (at(from), at(from + sweep));
        let d = format!(
            "M{x0} {y0}A{radius} {radius} 0 {} {} {x1} {y1}",
            (sweep.abs() > 180.0) as u8,
            (sweep > 0.0) as u8
        );
        if let Ok(g) = crate::path::parse(&self.gpu.factory, &d, false) {
            self.stroke_geometry(&g, width, p);
        }
    }

    /// Smooth line through points.
    pub fn curve(&self, pts: &[(f32, f32)], width: f32, p: impl Into<Paint>) {
        if let Some(g) = self.curve_geometry(pts, None) {
            self.stroke_geometry(&g, width, p);
        }
    }

    /// Fills the area between a smooth line and a horizontal base.
    pub fn area(&self, pts: &[(f32, f32)], base: f32, p: impl Into<Paint>) {
        if let Some(g) = self.curve_geometry(pts, Some(base)) {
            self.fill_geometry(&g, p);
        }
    }

    fn curve_geometry(&self, pts: &[(f32, f32)], base: Option<f32>) -> Option<ID2D1PathGeometry1> {
        use std::fmt::Write;
        let (first, last) = (pts.first()?, pts.last()?);
        let mut d = format!("M{} {}", first.0, first.1);
        for i in 0..pts.len() - 1 {
            // Catmull-Rom to Bézier.
            let (p0, p1, p2, p3) = (pts[i.saturating_sub(1)], pts[i], pts[i + 1], pts[(i + 2).min(pts.len() - 1)]);
            let c1 = (p1.0 + (p2.0 - p0.0) / 6.0, p1.1 + (p2.1 - p0.1) / 6.0);
            let c2 = (p2.0 - (p3.0 - p1.0) / 6.0, p2.1 - (p3.1 - p1.1) / 6.0);
            let _ = write!(d, "C{} {} {} {} {} {}", c1.0, c1.1, c2.0, c2.1, p2.0, p2.1);
        }
        if let Some(b) = base {
            let _ = write!(d, "L{} {b}L{} {b}Z", last.0, first.0);
        }
        crate::path::parse(&self.gpu.factory, &d, base.is_some()).ok()
    }

    pub fn fill_geometry(&self, g: &ID2D1PathGeometry1, p: impl Into<Paint>) {
        let Some(b) = self.make_brush(&p.into()) else { return };
        unsafe { self.dc.FillGeometry(g, &b, None) };
    }

    pub fn stroke_geometry(&self, g: &ID2D1PathGeometry1, width: f32, p: impl Into<Paint>) {
        let Some(b) = self.make_brush(&p.into()) else { return };
        unsafe { self.dc.DrawGeometry(g, &b, width, &self.round) };
    }

    /// SVG path drawn on a `view`×`view` grid, fitted into `r`. `stroke` 0 fills it.
    pub fn path(&mut self, d: &'static str, view: f32, r: Rect, stroke: f32, p: impl Into<Paint>) {
        let key = (d.as_ptr() as usize, d.len(), stroke == 0.0);
        if !self.paths.contains_key(&key) {
            let Ok(g) = crate::path::parse(&self.gpu.factory, d, stroke == 0.0) else { return };
            self.paths.insert(key, g);
        }
        let g = self.paths[&key].clone();
        let k = r.w.min(r.h) / view;
        self.push(Matrix3x2 { m11: k, m12: 0.0, m21: 0.0, m22: k, m31: r.cx() - view * k / 2.0, m32: r.cy() - view * k / 2.0 });
        if stroke == 0.0 { self.fill_geometry(&g, p) } else { self.stroke_geometry(&g, stroke, p) }
        self.pop();
    }

    /// The closed shape of an SVG path, to clip with it.
    pub fn geometry(&self, d: &str) -> Option<ID2D1Geometry> {
        crate::path::parse(&self.gpu.factory, d, true).ok().map(|g| g.into())
    }

    /// Any SVG path, in canvas coordinates.
    pub fn shape(&self, d: &str, stroke: f32, p: impl Into<Paint>) {
        if let Ok(g) = crate::path::parse(&self.gpu.factory, d, stroke == 0.0) {
            if stroke == 0.0 { self.fill_geometry(&g, p) } else { self.stroke_geometry(&g, stroke, p) }
        }
    }

    // ---------- Shadows and glass ----------

    /// What is drawn from here to `shadow_end` throws one soft shadow with its own shape. No glass inside.
    pub fn shadow_begin(&mut self) {
        unsafe {
            if let Ok(l) = self.dc.CreateCommandList() {
                let before = self.dc.GetTarget().ok();
                self.dc.SetTarget(&l);
                self.lists.push((l, before));
            }
        }
    }

    pub fn shadow_end(&mut self, blur: f32, dy: f32, color: Color) {
        let Some((l, before)) = self.lists.pop() else { return };
        unsafe {
            self.dc.SetTarget(before.as_ref());
            if l.Close().is_err() {
                return;
            }
            self.dc.SetTransform(&Matrix3x2::identity());
            if let Ok(e) = self.dc.CreateEffect(&CLSID_D2D1Shadow) {
                let c = [color.r, color.g, color.b, color.a];
                let bytes = |v: &[f32]| std::slice::from_raw_parts(v.as_ptr() as *const u8, size_of_val(v)).to_vec();
                e.SetInput(0, &l, true);
                let _ = e.SetValue(D2D1_SHADOW_PROP_BLUR_STANDARD_DEVIATION.0 as u32, D2D1_PROPERTY_TYPE_FLOAT, &bytes(&[blur]));
                let _ = e.SetValue(D2D1_SHADOW_PROP_COLOR.0 as u32, D2D1_PROPERTY_TYPE_VECTOR4, &bytes(&c));
                if let Ok(o) = e.GetOutput() {
                    self.dc.DrawImage(&o, Some(&v(0.0, dy)), None, D2D1_INTERPOLATION_MODE_LINEAR, D2D1_COMPOSITE_MODE_SOURCE_OVER);
                }
            }
            self.dc.DrawImage(&l, None, None, D2D1_INTERPOLATION_MODE_LINEAR, D2D1_COMPOSITE_MODE_SOURCE_OVER);
            self.dc.SetTransform(&self.now);
        }
    }

    /// Soft shadow of a rounded box. The blurred corners are made once and stretched, so it costs nine draws.
    pub fn shadow(&mut self, r: Rect, radius: f32, blur: f32, dy: f32, color: Color) {
        let blur = blur.max(1.0);
        let radius = radius.min(r.w / 2.0).min(r.h / 2.0).max(0.0);
        let (k, b) = ((radius * self.scale).round() as u32, (blur * self.scale).round().max(1.0) as u32);
        let key = (k, b, [color.r, color.g, color.b, color.a].map(|f| (f * 255.0) as u32));
        // The corner covers the blur outside plus the radius and blur inside.
        let corner = (b + k.max(b)).max(2);
        let side = corner * 2 + 1;
        if !self.shadows.contains_key(&key) {
            let mut px = vec![0u8; (side * side * 4) as usize];
            let half = side as f32 / 2.0 - b as f32;
            let sigma = b as f32 / 2.2;
            for y in 0..side {
                for x in 0..side {
                    let (qx, qy) = ((x as f32 + 0.5 - side as f32 / 2.0).abs(), (y as f32 + 0.5 - side as f32 / 2.0).abs());
                    let (dx, dy) = (qx - half + k as f32, qy - half + k as f32);
                    let d = dx.max(dy).min(0.0) + (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt() - k as f32;
                    // Logistic curve: close to a Gaussian edge.
                    let mut a = 1.0 / (1.0 + (d / sigma * 1.7).exp());
                    a *= (1.0 - (d / b as f32).max(0.0)).clamp(0.0, 1.0).powf(0.35); // reaches zero at the border
                    let a = a * color.a * 255.0;
                    let i = ((y * side + x) * 4) as usize;
                    px[i] = (color.b * a) as u8;
                    px[i + 1] = (color.g * a) as u8;
                    px[i + 2] = (color.r * a) as u8;
                    px[i + 3] = a as u8;
                }
            }
            let Ok(img) = Image::from_pixels(&self.gpu, &crate::image::Pixels { w: side, h: side, data: px }) else { return };
            self.shadows.insert(key, img.bmp);
        }
        let bmp = self.shadows[&key].clone();
        let (s, c) = (side as f32, corner as f32);
        let o = b as f32 / self.scale;
        let out = rect(r.x - o, r.y - o + dy, r.w + 2.0 * o, r.h + 2.0 * o);
        let cl = (c / self.scale).min(out.w / 2.0).min(out.h / 2.0);
        let cut = |a: f32, b: f32, n: usize| [(a, cl), (a + cl, (b - 2.0 * cl).max(0.0)), (a + b - cl, cl)][n];
        let src = |n: usize| [(0.0, c), (c, 1.0), (s - c, c)][n];
        for iy in 0..3 {
            for ix in 0..3 {
                let ((dx, dw), (dyy, dh)) = (cut(out.x, out.w, ix), cut(out.y, out.h, iy));
                if dw <= 0.0 || dh <= 0.0 {
                    continue;
                }
                let ((sx, sw), (sy, sh)) = (src(ix), src(iy));
                unsafe {
                    self.dc.DrawBitmap(
                        &bmp,
                        Some(&rect(dx, dyy, dw, dh).into()),
                        1.0,
                        D2D1_INTERPOLATION_MODE_LINEAR,
                        Some(&rect(sx, sy, sw, sh).into()),
                        None,
                    )
                };
            }
        }
    }

    /// Glass over the wallpaper. Returns the colour that reads on it: near black or white.
    pub fn glass(&mut self, r: Rect, radius: f32, st: &GlassStyle) -> Color {
        self.glass_group(&[(r, radius)], st)
    }

    /// The face glass over `r` would show, so that loose pieces of one panel all share it.
    pub fn glass_face(&self, r: Rect, st: &GlassStyle) -> Face {
        let (m, s) = (self.now, self.scale);
        let px = rect(self.origin.0 + (r.x * m.m11 + m.m31) * s, self.origin.1 + (r.y * m.m22 + m.m32) * s, r.w * m.m11 * s, r.h * m.m22 * s);
        self.backdrop.as_ref().map_or(Face::Dark, |b| b.face(px, st))
    }

    /// Several shapes of one piece of glass; the ones close together join like drops (`GlassStyle::merge`).
    pub fn glass_group(&mut self, shapes: &[(Rect, f32)], st: &GlassStyle) -> Color {
        let ink = |f: Face| if f == Face::Light { Color::hex(0x111114) } else { Color::WHITE };
        let Some(back) = self.backdrop.clone().filter(|_| !shapes.is_empty()) else {
            // No wallpaper known: a plain panel, so nothing disappears.
            let face = st.face.unwrap_or(Face::Dark);
            for (r, k) in shapes {
                self.fill(*r, *k, if face == Face::Light { Color::hex(0xF2F2F5).a(0.92) } else { Color::hex(0x1A1A1E).a(0.92) });
            }
            return ink(face);
        };
        let s = self.scale;
        // The panel may be inside a moved or scaled group: look at the part of the wallpaper it really covers.
        let (m, k) = (self.now, self.now.m11.abs().max(0.01));
        let to = |r: &Rect| {
            rect(
                self.origin.0 + (r.x * m.m11 + m.m31) * s,
                self.origin.1 + (r.y * m.m22 + m.m32) * s,
                r.w * k * s,
                r.h * k * s,
            )
        };
        let px: Vec<Shape> = shapes.iter().map(|(r, rad)| Shape { rect: to(r), radius: rad * k * s }).collect();
        let all = px.iter().skip(1).fold(px[0].rect, |a, b| a.union(&b.rect));
        self.glass_now = Some(self.glass_now.map_or(all, |g| g.union(&all)));
        // Room around for the shadow.
        let room = (st.shadow.0 + st.shadow.1 * 1.4 + 3.0) * k * s;
        let (x0, y0) = ((all.x - room).floor(), (all.y - room).floor());
        let area = rect(x0, y0, (all.right() + room).ceil() - x0, (all.bottom() + room).ceil() - y0);
        // Quarter-pixel steps are enough to notice a change.
        let q = |f: f32| (f * 4.0).round() as i32;
        let key: Vec<i32> = px.iter().flat_map(|p| [q(p.rect.x), q(p.rect.y), q(p.rect.w), q(p.rect.h), q(p.radius)]).collect();
        let (ver, frame) = (back.version.get(), self.frame);
        let face = back.face(all, st);
        let mut panels = self.panels.borrow_mut();
        let i = match panels.iter().position(|p| p.key == key && p.style == *st) {
            Some(i) if panels[i].version == ver => i,
            found => {
                let (w, h) = (area.w as u32, area.h as u32);
                // Else, reuse the texture of a panel no longer on screen if it has the same size.
                let i = match found.or_else(|| panels.iter().position(|p| p.used < frame && Gpu::size(&p.image.tex) == (w, h))) {
                    Some(i) => i,
                    None => {
                        let made = self.gpu.texture(w, h, false).and_then(|t| Ok((self.gpu.rtv(&t)?, Image::wrap(&self.gpu, t)?)));
                        let Ok((target, image)) = made else { return ink(face) };
                        panels.push(Panel { key: vec![], style: *st, version: 0, used: frame, target, image });
                        panels.len() - 1
                    }
                };
                unsafe {
                    let _ = self.dc.Flush(None, None);
                }
                back.render(&panels[i].target, area, &px, st, k * s);
                let p = &mut panels[i];
                (p.key, p.style, p.version) = (key, *st, ver);
                i
            }
        };
        panels[i].used = frame;
        let bmp = panels[i].image.bmp.clone();
        drop(panels);
        let back_to = |v: f32, o: f32, d: f32, m: f32| ((v - o) / s - d) / m;
        let (x, y) = (back_to(area.x, self.origin.0, m.m31, m.m11), back_to(area.y, self.origin.1, m.m32, m.m22));
        self.bitmap(&bmp, rect(x, y, area.w / (k * s), area.h / (k * s)), 1.0, None);
        ink(face)
    }

    // ---------- Pictures ----------

    fn bitmap(&self, bmp: &ID2D1Bitmap1, r: Rect, opacity: f32, src: Option<Rect>) {
        let src = src.map(D2D_RECT_F::from);
        unsafe {
            self.dc.DrawBitmap(
                bmp,
                Some(&r.into()),
                opacity,
                D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC,
                src.as_ref().map(|s| s as *const _),
                None,
            )
        };
    }

    /// Whole picture stretched to the box.
    pub fn image(&self, img: &Image, r: Rect, opacity: f32) {
        self.bitmap(&img.bmp, r, opacity, None);
    }

    /// Picture covering a rounded box, cropped at the sides it does not fit.
    pub fn cover(&self, img: &Image, r: Rect, radius: f32, opacity: f32) {
        let src = r.cover(img.w, img.h);
        if radius <= 0.0 {
            return self.bitmap(&img.bmp, r, opacity, Some(src));
        }
        unsafe {
            let props = D2D1_BITMAP_BRUSH_PROPERTIES1 {
                extendModeX: D2D1_EXTEND_MODE_CLAMP,
                extendModeY: D2D1_EXTEND_MODE_CLAMP,
                interpolationMode: D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC,
            };
            let k = r.w / src.w;
            let bp = D2D1_BRUSH_PROPERTIES {
                opacity,
                transform: Matrix3x2 { m11: k, m12: 0.0, m21: 0.0, m22: k, m31: r.x - src.x * k, m32: r.y - src.y * k },
            };
            if let Ok(b) = self.dc.CreateBitmapBrush(&img.bmp, Some(&props), Some(&bp)) {
                self.dc.FillRoundedRectangle(&rr(r, radius), &b);
            }
        }
    }

    // ---------- Text ----------

    fn format(&self, f: &Font) -> Option<IDWriteTextFormat> {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (f.family, (f.size * 100.0) as u32, f.weight, f.italic, f.stretch).hash(&mut h);
        let key = h.finish();
        if let Some(t) = self.gpu.formats.borrow().get(&key) {
            return Some(t.clone());
        }
        unsafe {
            let own = self.gpu.own_families.borrow().iter().any(|n| n == f.family);
            let fonts = self.gpu.fonts.borrow();
            let t = self
                .gpu
                .dwrite
                .CreateTextFormat(
                    &HSTRING::from(f.family),
                    if own { fonts.as_ref().and_then(|c| c.cast::<IDWriteFontCollection>().ok()) } else { None }.as_ref(),
                    DWRITE_FONT_WEIGHT(f.weight as i32),
                    if f.italic { DWRITE_FONT_STYLE_ITALIC } else { DWRITE_FONT_STYLE_NORMAL },
                    DWRITE_FONT_STRETCH(f.stretch as i32),
                    f.size.max(0.5),
                    windows_core::w!("es-ES"),
                )
                .ok()?;
            self.gpu.formats.borrow_mut().insert(key, t.clone());
            Some(t)
        }
    }

    pub fn layout(&self, s: &str, f: &Font, w: f32, h: f32) -> Option<IDWriteTextLayout> {
        let t: Vec<u16> = s.encode_utf16().collect();
        unsafe {
            let l = self.gpu.dwrite.CreateTextLayout(&t, &self.format(f)?, w.max(0.0), h.max(0.0)).ok()?;
            let all = DWRITE_TEXT_RANGE { startPosition: 0, length: t.len() as u32 };
            if f.track != 0.0
                && let Ok(l1) = l.cast::<IDWriteTextLayout1>()
            {
                let _ = l1.SetCharacterSpacing(0.0, f.track * f.size / 1000.0, 0.0, all);
            }
            if f.lead > 0.0 {
                let _ = l.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, f.lead * f.size, f.lead * f.size * 0.8);
            }
            let _ = l.SetWordWrapping(if f.wrap { DWRITE_WORD_WRAPPING_WRAP } else { DWRITE_WORD_WRAPPING_NO_WRAP });
            if let Ok(sign) = self.gpu.dwrite.CreateEllipsisTrimmingSign(&l) {
                let trim = DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, delimiter: 0, delimiterCount: 0 };
                let _ = l.SetTrimming(&trim, &sign);
            }
            Some(l)
        }
    }

    /// Width and height of a text.
    pub fn measure(&self, s: &str, f: &Font, max_w: f32) -> (f32, f32) {
        let Some(l) = self.layout(s, f, max_w, 1e5) else { return (0.0, 0.0) };
        let mut m = DWRITE_TEXT_METRICS::default();
        unsafe {
            let _ = l.GetMetrics(&mut m);
        }
        (m.widthIncludingTrailingWhitespace - f.track * f.size / 1000.0, m.height)
    }

    pub fn text(&self, s: &str, r: Rect, f: &Font, p: impl Into<Paint>, h: Align, va: VAlign) {
        if s.is_empty() {
            return;
        }
        let Some(l) = self.layout(s, f, r.w, r.h) else { return };
        let Some(b) = self.make_brush(&p.into()) else { return };
        unsafe {
            let _ = l.SetTextAlignment(match h {
                Align::Left => DWRITE_TEXT_ALIGNMENT_LEADING,
                Align::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
                Align::Right => DWRITE_TEXT_ALIGNMENT_TRAILING,
            });
            let _ = l.SetParagraphAlignment(match va {
                VAlign::Top => DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
                VAlign::Middle => DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                VAlign::Bottom => DWRITE_PARAGRAPH_ALIGNMENT_FAR,
            });
            self.dc.DrawTextLayout(v(r.x, r.y), &l, &b, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT);
        }
    }

    /// One line at a point, no box to fit in.
    pub fn label(&self, s: &str, x: f32, y: f32, f: &Font, p: impl Into<Paint>, h: Align) {
        let r = match h {
            Align::Left => rect(x, y, 4000.0, f.size * 2.0),
            Align::Center => rect(x - 2000.0, y, 4000.0, f.size * 2.0),
            Align::Right => rect(x - 4000.0, y, 4000.0, f.size * 2.0),
        };
        self.text(s, r, f, p, h, VAlign::Top);
    }

    /// Icon of the system's icon font, centred in the box.
    pub fn icon(&self, glyph: &str, r: Rect, size: f32, p: impl Into<Paint>) {
        self.text(glyph, r.inset(-size), &Font::new(ICON_FONT, size, 400), p, Align::Center, VAlign::Middle);
    }

    /// Outline of a text, to stroke it or to use it as a mask. The baseline starts at 0,0. Returns it with its width.
    pub fn outline(&self, s: &str, f: &Font) -> Option<(ID2D1PathGeometry1, f32)> {
        unsafe {
            let own = self.gpu.own_families.borrow().iter().any(|n| n == f.family);
            let coll: IDWriteFontCollection = if own {
                self.gpu.fonts.borrow().as_ref()?.cast().ok()?
            } else {
                let mut c = None;
                self.gpu.dwrite.cast::<IDWriteFactory>().ok()?.GetSystemFontCollection(&mut c, false).ok()?;
                c?
            };
            let (mut i, mut found) = (0, windows_core::BOOL(0));
            coll.FindFamilyName(&HSTRING::from(f.family), &mut i, &mut found).ok()?;
            if !found.as_bool() {
                coll.FindFamilyName(windows_core::w!("Segoe UI"), &mut i, &mut found).ok()?;
            }
            let style = if f.italic { DWRITE_FONT_STYLE_ITALIC } else { DWRITE_FONT_STYLE_NORMAL };
            let face = coll
                .GetFontFamily(i)
                .ok()?
                .GetFirstMatchingFont(DWRITE_FONT_WEIGHT(f.weight as i32), DWRITE_FONT_STRETCH(f.stretch as i32), style)
                .ok()?
                .CreateFontFace()
                .ok()?;
            let cp: Vec<u32> = s.chars().map(|c| c as u32).collect();
            let mut gi = vec![0u16; cp.len()];
            face.GetGlyphIndices(cp.as_ptr(), cp.len() as u32, gi.as_mut_ptr()).ok()?;
            let mut gm = vec![DWRITE_GLYPH_METRICS::default(); cp.len()];
            face.GetDesignGlyphMetrics(gi.as_ptr(), gi.len() as u32, gm.as_mut_ptr(), false).ok()?;
            let mut fm = DWRITE_FONT_METRICS::default();
            face.GetMetrics(&mut fm);
            let k = f.size / fm.designUnitsPerEm as f32;
            let adv: Vec<f32> = gm.iter().map(|g| g.advanceWidth as f32 * k + f.track * f.size / 1000.0).collect();
            let g = self.gpu.factory.CreatePathGeometry().ok()?;
            let sink = g.Open().ok()?;
            face.GetGlyphRunOutline(f.size, gi.as_ptr(), Some(adv.as_ptr()), None, gi.len() as u32, false, false, &sink).ok()?;
            sink.Close().ok()?;
            // Variable fonts overlap their strokes: join them, or the outline shows the inner lines.
            let joined = self.gpu.factory.CreatePathGeometry().ok()?;
            let to = joined.Open().ok()?;
            g.Outline(None, D2D1_DEFAULT_FLATTENING_TOLERANCE, &to).ok()?;
            to.Close().ok()?;
            Some((joined, adv.iter().sum()))
        }
    }

    /// Draws into a picture of its own, in logical pixels.
    pub fn offscreen(gpu: &Rc<Gpu>, w: f32, h: f32, scale: f32, clear: Color, f: impl FnOnce(&mut Canvas)) -> Result<Image> {
        let t = gpu.texture((w * scale).round() as u32, (h * scale).round() as u32, false)?;
        let mut c = Canvas::new(gpu, scale)?;
        c.begin(&t, clear)?;
        f(&mut c);
        c.end()?;
        Image::wrap(gpu, t)
    }
}
