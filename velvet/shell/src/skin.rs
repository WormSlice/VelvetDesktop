//! What panels are made of: glass over the wallpaper, or a plain colour the person chose.
use crate::monitors::Monitor;
use velvet_core::mods::Mod;
use velvet_gfx::controls::Ink;
use velvet_gfx::{Canvas, Color, Face, GlassStyle, Rect, Ui, rect, window::Window};

/// The glass of a loose piece: a button, a card. 0 clear .. 1 nearly solid, like all of them.
pub fn piece(v: f32) -> GlassStyle {
    GlassStyle { refraction: 1.0, dispersion: 0.35, specular: 0.55, ..GlassStyle::REGULAR }.solid(v)
}

/// A loose piece over a veil: nothing behind it is sharper than what is around it.
pub fn piece_on_veil(v: f32) -> GlassStyle {
    let g = piece(v);
    GlassStyle { frost: g.frost.max(crate::popup::VEIL), ..g }
}

/// Windows' accent colour.
pub fn accent() -> Color {
    use windows::Win32::Graphics::Dwm::DwmGetColorizationColor;
    let (mut c, mut b) = (0u32, windows_core::BOOL(0));
    unsafe {
        let _ = DwmGetColorizationColor(&mut c, &mut b);
    }
    let (h, s, v) = Color::hex(c & 0xFFFFFF).to_hsv();
    // Very dark accents would not be seen on dark panels.
    Color::from_hsv(h, s, v.max(0.72))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Skin {
    Glass(GlassStyle),
    Solid(Color),
}

impl Skin {
    pub const GRAPHITE: Color = Color::hex(0x17181C);

    /// For panels that open from the bar: they match it.
    pub fn of_bar(m: &Mod) -> Skin {
        let own = Color::parse(&m.bar_color);
        match m.theme() {
            "Lisa" | "Relieve" | "Línea" => Skin::Solid(own.unwrap_or(Self::GRAPHITE)),
            _ => Skin::glass(m.glass_blur as f32 / 100.0, own),
        }
    }

    /// For a panel with its own settings.
    pub fn of_panel(m: &Mod) -> Skin {
        Skin::glass(m.glass_blur as f32 / 100.0, Color::parse(&m.bar_color))
    }

    /// 0 clear .. 1 nearly solid.
    pub fn glass(solid: f32, tint: Option<Color>) -> Skin {
        Skin::Glass(GlassStyle::REGULAR.sized(300.0).solid(solid).dye(tint, solid))
    }

    /// A plain colour that also lets the wallpaper through, as much as the person wants.
    pub fn plain(c: Color, solid: f32) -> Skin {
        if solid > 0.97 {
            return Skin::Solid(c);
        }
        let g = GlassStyle { refraction: 0.0, rim: 0.05, rim_shade: 0.0, ..GlassStyle::REGULAR }.sized(300.0).solid(solid).tint(c.a(0.06 + 0.92 * solid.powf(0.8)));
        // Almost without colour, what reads on it depends on the wallpaper.
        Skin::Glass(GlassStyle { face: (solid > 0.2).then_some(if c.luma() > 0.5 { Face::Light } else { Face::Dark }), ..g })
    }

    pub fn face(self, f: Option<Face>) -> Skin {
        match self {
            Skin::Glass(g) => Skin::Glass(GlassStyle { face: f, ..g }),
            s => s,
        }
    }

    /// Paints the panel and returns the colour that reads on it.
    pub fn panel(&self, c: &mut Canvas, r: Rect, radius: f32) -> Color {
        match self {
            Skin::Glass(g) => {
                // The clearer the glass, the less it weighs.
                c.shadow(r, radius, 26.0, 9.0, Color::BLACK.a(0.26 * (g.shadow.2 / 0.29).min(1.0)));
                c.glass(r, radius, &GlassStyle { shadow: (0.0, 1.0, 0.0), ..*g })
            }
            Skin::Solid(p) => {
                c.shadow(r, radius, 26.0, 9.0, Color::BLACK.a(0.34));
                c.fill(r, radius, *p);
                c.stroke(r, radius, 1.0, p.ink().fade(0.09));
                p.ink()
            }
        }
    }

    pub fn ink(&self, c: &mut Canvas, r: Rect, radius: f32) -> Ink {
        Ink::new(self.panel(c, r, radius), accent())
    }
}

/// Puts behind this window's glass what is there: the program under it or the wallpaper. Call it at the start of each
/// paint.
pub fn behind(ui: &mut Ui, win: &Window) {
    wall(ui, win);
    let r = win.rect();
    let Some((_, m)) = crate::walls::backdrop_at(r.cx(), r.cy()) else { return };
    // Until it has drawn once, all of it may be glass.
    let glass = if ui.c.is_first() { Some(rect(r.x - m.x, r.y - m.y, r.w, r.h)) } else { ui.c.glass_was };
    if let Some(b) = crate::under::at(win, glass, m) {
        ui.c.backdrop = Some(b);
    }
}

/// Always the wallpaper: for what covers the whole screen.
pub fn wall(ui: &mut Ui, win: &Window) {
    let r = win.rect();
    if let Some((b, m)) = crate::walls::backdrop_at(r.cx(), r.cy()) {
        ui.c.backdrop = Some(b);
        ui.c.origin = (r.x - m.x, r.y - m.y);
    }
}

/// The monitor a window or point is on.
pub fn monitor_at(x: f32, y: f32) -> Option<Monitor> {
    let v = crate::monitors::all();
    v.iter().find(|m| m.rect.contains(x, y)).or(v.iter().find(|m| m.primary)).cloned()
}
