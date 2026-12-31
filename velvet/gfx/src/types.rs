use windows::Win32::Graphics::Direct2D::Common::{D2D_RECT_F, D2D1_COLOR_F};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const WHITE: Color = Color::hex(0xFFFFFF);
    pub const BLACK: Color = Color::hex(0x000000);
    pub const CLEAR: Color = Color { r: 0.0, g: 0.0, b: 0.0, a: 0.0 };

    pub const fn hex(v: u32) -> Color {
        Color {
            r: ((v >> 16) & 255) as f32 / 255.0,
            g: ((v >> 8) & 255) as f32 / 255.0,
            b: (v & 255) as f32 / 255.0,
            a: 1.0,
        }
    }

    pub const fn a(self, a: f32) -> Color {
        Color { a, ..self }
    }

    /// Multiplies the current opacity.
    pub fn fade(self, k: f32) -> Color {
        Color { a: self.a * k.clamp(0.0, 1.0), ..self }
    }

    pub fn mix(self, o: Color, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        let l = |a: f32, b: f32| a + (b - a) * t;
        Color { r: l(self.r, o.r), g: l(self.g, o.g), b: l(self.b, o.b), a: l(self.a, o.a) }
    }

    /// Perceived brightness, 0..1.
    pub fn luma(self) -> f32 {
        0.299 * self.r + 0.587 * self.g + 0.114 * self.b
    }

    /// Black or white, whichever reads better on this colour.
    pub fn ink(self) -> Color {
        if self.luma() > 0.6 { Color::hex(0x111114) } else { Color::WHITE }
    }

    /// `#RGB`, `#RRGGBB` or `#AARRGGBB`.
    pub fn parse(s: &str) -> Option<Color> {
        let s = s.trim().trim_start_matches('#');
        let v = u32::from_str_radix(s, 16).ok()?;
        match s.len() {
            3 => Some(Color::hex(((v >> 8) & 15) * 0x110000 + ((v >> 4) & 15) * 0x1100 + (v & 15) * 0x11)),
            6 => Some(Color::hex(v)),
            8 => Some(Color::hex(v & 0xFFFFFF).a((v >> 24) as f32 / 255.0)),
            _ => None,
        }
    }

    pub fn to_hex(self) -> String {
        let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!("#{:02X}{:02X}{:02X}", b(self.r), b(self.g), b(self.b))
    }

    pub fn from_hsv(h: f32, s: f32, v: f32) -> Color {
        let f = |n: f32| {
            let k = (n + h * 6.0).rem_euclid(6.0);
            v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)
        };
        Color { r: f(5.0), g: f(3.0), b: f(1.0), a: 1.0 }
    }

    pub fn to_hsv(self) -> (f32, f32, f32) {
        let (mx, mn) = (self.r.max(self.g).max(self.b), self.r.min(self.g).min(self.b));
        let d = mx - mn;
        let h = if d < 1e-5 {
            0.0
        } else if mx == self.r {
            ((self.g - self.b) / d).rem_euclid(6.0)
        } else if mx == self.g {
            (self.b - self.r) / d + 2.0
        } else {
            (self.r - self.g) / d + 4.0
        };
        (h / 6.0, if mx > 0.0 { d / mx } else { 0.0 }, mx)
    }
}

impl From<Color> for D2D1_COLOR_F {
    fn from(c: Color) -> Self {
        D2D1_COLOR_F { r: c.r, g: c.g, b: c.b, a: c.a }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}

impl Rect {
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub fn cx(&self) -> f32 {
        self.x + self.w / 2.0
    }
    pub fn cy(&self) -> f32 {
        self.y + self.h / 2.0
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }
    /// Shrinks every side (negative grows).
    pub fn inset(&self, d: f32) -> Rect {
        rect(self.x + d, self.y + d, (self.w - 2.0 * d).max(0.0), (self.h - 2.0 * d).max(0.0))
    }
    pub fn pad(&self, x: f32, y: f32) -> Rect {
        rect(self.x + x, self.y + y, (self.w - 2.0 * x).max(0.0), (self.h - 2.0 * y).max(0.0))
    }
    pub fn shift(&self, dx: f32, dy: f32) -> Rect {
        rect(self.x + dx, self.y + dy, self.w, self.h)
    }
    /// Takes `n` off the top and returns it.
    pub fn cut_top(&mut self, n: f32) -> Rect {
        let r = rect(self.x, self.y, self.w, n);
        self.y += n;
        self.h = (self.h - n).max(0.0);
        r
    }
    pub fn cut_bottom(&mut self, n: f32) -> Rect {
        self.h = (self.h - n).max(0.0);
        rect(self.x, self.bottom(), self.w, n)
    }
    pub fn cut_left(&mut self, n: f32) -> Rect {
        let r = rect(self.x, self.y, n, self.h);
        self.x += n;
        self.w = (self.w - n).max(0.0);
        r
    }
    pub fn cut_right(&mut self, n: f32) -> Rect {
        self.w = (self.w - n).max(0.0);
        rect(self.right(), self.y, n, self.h)
    }
    /// A `w`×`h` box centred in this one.
    pub fn center(&self, w: f32, h: f32) -> Rect {
        rect(self.cx() - w / 2.0, self.cy() - h / 2.0, w, h)
    }
    pub fn union(&self, o: &Rect) -> Rect {
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        rect(x, y, self.right().max(o.right()) - x, self.bottom().max(o.bottom()) - y)
    }
    /// The part both have.
    pub fn and(&self, o: Rect) -> Rect {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        Rect { x, y, w: (self.right().min(o.right()) - x).max(0.0), h: (self.bottom().min(o.bottom()) - y).max(0.0) }
    }
    pub fn intersects(&self, o: &Rect) -> bool {
        self.x < o.right() && o.x < self.right() && self.y < o.bottom() && o.y < self.bottom()
    }
    pub fn lerp(&self, o: &Rect, t: f32) -> Rect {
        let l = |a: f32, b: f32| a + (b - a) * t;
        rect(l(self.x, o.x), l(self.y, o.y), l(self.w, o.w), l(self.h, o.h))
    }
    /// Scales a `w`×`h` picture to cover this box and returns the part of the picture that shows.
    pub fn cover(&self, w: f32, h: f32) -> Rect {
        let k = (self.w / w).max(self.h / h).max(1e-6);
        let (sw, sh) = (self.w / k, self.h / k);
        rect((w - sw) / 2.0, (h - sh) / 2.0, sw, sh)
    }
    /// Scales a `w`×`h` picture to fit inside this box.
    pub fn fit(&self, w: f32, h: f32) -> Rect {
        let k = (self.w / w).min(self.h / h);
        self.center(w * k, h * k)
    }
}

impl From<Rect> for D2D_RECT_F {
    fn from(r: Rect) -> Self {
        D2D_RECT_F { left: r.x, top: r.y, right: r.right(), bottom: r.bottom() }
    }
}

#[test]
fn colors_round_trip() {
    let c = Color::parse("#E8634F").unwrap();
    assert_eq!(c.to_hex(), "#E8634F");
    let (h, s, v) = c.to_hsv();
    assert_eq!(Color::from_hsv(h, s, v).to_hex(), "#E8634F");
    assert_eq!(Color::parse("#80FF0000").unwrap().a, 128.0 / 255.0);
    assert!(Color::parse("zz").is_none());
}
