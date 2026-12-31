//! The wallpaper of the main screen, playing inside the window, and the colours the window takes from it.
use crate::kit::Look;
use std::rc::Rc;
use velvet_core::settings::scaler;
use velvet_gfx::{Backdrop, Canvas, Color, GlassPass, GlassStyle, Image, Rect, Ui, image, rect, ui};
use velvet_shell::walls::{self, Show};

/// Big enough for the largest place that shows it.
const SIZE: (u32, u32) = (1600, 900);

#[derive(Default)]
pub struct Wall {
    key: String,
    show: Option<Show>,
    /// A copy of its first moment: what is behind the glass and the widgets, and what is seen while the next one opens.
    pub still: Option<Image>,
    pub backdrop: Option<Rc<Backdrop>>,
    pass: Option<Rc<GlassPass>>,
    sky: Option<Image>,
    before: Option<Image>,
    /// The wallpaper these colours come from.
    dressed: String,
    pub accent: Option<Color>,
}

impl Wall {
    /// `live` = it moves. Opens the new one when it changes.
    pub fn tick(&mut self, ui: &mut Ui, key: &str, a: &velvet_core::adjust::Adjust, scaling: i32, live: bool) {
        let gpu = velvet_shell::gpu();
        if key != self.key {
            self.key = key.into();
            self.show = None;
            let Some(w) = walls::resolve(key) else { return };
            if w.kind.is_program() {
                if let Some(i) = w.thumb.as_ref().and_then(|t| Image::load(&gpu, t, 1600).ok()) {
                    self.dress(&i);
                }
                return;
            }
            self.show = Show::open(&gpu, &w, SIZE).inspect_err(|e| velvet_shell::log(&format!("vista previa: {}", e.message()))).ok();
        }
        // Its colours are still those of the one before.
        let first = self.dressed != self.key;
        if let Some(s) = &mut self.show {
            if live || first {
                let mouse = ui.mouse.map_or((0.5, 0.5), |(x, y)| ((x / ui.c.w).clamp(0.0, 1.0), (y / ui.c.h).clamp(0.0, 1.0)));
                let wait = s.tick(mouse, a, if scaling == scaler::NONE { scaler::UNIFORM_FILL } else { scaling });
                ui.after(if first { wait.min(0.03) } else { wait });
            }
            if first && let Some(i) = s.image().cloned() {
                self.dress(&i);
            }
        }
    }

    fn dress(&mut self, img: &Image) {
        self.dressed = self.key.clone();
        let gpu = velvet_shell::gpu();
        let Ok(copy) = Canvas::offscreen(&gpu, 960.0, 540.0, 1.0, Color::BLACK, |c| c.cover(img, rect(0.0, 0.0, 960.0, 540.0), 0.0, 1.0)) else { return };
        self.accent = image::read(&gpu, &copy.tex).ok().map(|p| p.accent());
        if self.pass.is_none() {
            self.pass = GlassPass::new(&gpu).ok().map(Rc::new);
        }
        if let Some(p) = &self.pass
            && let Ok(b) = Backdrop::from_image(&gpu, p, &copy)
        {
            let b = Rc::new(b);
            self.backdrop = Some(b.clone());
            // The same picture, so soft that only its colours are left.
            let soft = Canvas::offscreen(&gpu, 960.0, 540.0, 1.0, Color::BLACK, |c| {
                c.backdrop = Some(b);
                let g = GlassStyle { frost: 90.0, refraction: 0.0, dispersion: 0.0, specular: 0.0, rim: 0.0, rim_shade: 0.0, shadow: (0.0, 1.0, 0.0), ..GlassStyle::REGULAR };
                c.glass(rect(0.0, 0.0, 960.0, 540.0), 0.0, &g);
            });
            self.before = self.sky.take();
            self.sky = soft.ok();
        }
        self.still = Some(copy);
    }

    pub fn image(&self) -> Option<&Image> {
        self.show.as_ref().and_then(|s| s.image()).or(self.still.as_ref())
    }

    /// The background of the window.
    pub fn paint_sky(&self, ui: &mut Ui, look: &Look) {
        let all = ui.c.bounds();
        ui.c.fill(all, 0.0, look.base);
        let t = ui.spring_from(ui::id(("sky", &self.dressed)), 0.0, 1.0, 0.9, 1.0);
        let k = if look.dark() { 0.42 } else { 0.10 };
        for (img, o) in [(&self.before, 1.0 - t), (&self.sky, t)] {
            if let Some(i) = img.as_ref().filter(|_| o > 0.0) {
                ui.c.cover(i, all, 0.0, k * o);
            }
        }
    }

    /// Its colours alone, inside `r`.
    pub fn paint_soft(&self, ui: &mut Ui, r: Rect) {
        if let Some(i) = &self.sky {
            ui.c.cover(i, r, 0.0, 1.0);
        }
    }

    /// How bright it is behind a part of the place `on` where it is shown.
    pub fn brightness(&self, on: Rect, part: Rect) -> f32 {
        let Some(b) = &self.backdrop else { return 0.3 };
        // It covers that place, cut at the sides or above and below.
        let k = (on.w / 960.0).max(on.h / 540.0);
        let (x0, y0) = (on.cx() - 480.0 * k, on.cy() - 270.0 * k);
        b.brightness(rect((part.x - x0) / k, (part.y - y0) / k, part.w / k, part.h / k))
    }
}
