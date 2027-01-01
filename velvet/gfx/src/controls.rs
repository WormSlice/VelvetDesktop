//! The controls every panel and page shares. Colours come from one ink that reads on the surface, plus an accent.
use crate::ui::Response;
use crate::canvas::Paint;
use crate::{Align, Color, Font, Id, Rect, Ui, VAlign, rect, ui};
use windows::Win32::Foundation::{HANDLE, HGLOBAL};
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ink {
    pub text: Color,
    pub accent: Color,
}

impl Ink {
    /// The accent is made lighter or darker until it can be read on the surface.
    pub fn new(text: Color, accent: Color) -> Ink {
        let l = accent.luma();
        let accent = if text.luma() > 0.5 { accent.mix(Color::WHITE, ((0.52 - l) * 0.9).max(0.0)) } else { accent.mix(Color::BLACK, ((l - 0.5) * 0.9).max(0.0)) };
        Ink { text, accent }
    }
    /// Secondary text.
    pub fn soft(&self) -> Color {
        self.text.fade(0.68)
    }
    /// Hints and disabled things.
    pub fn faint(&self) -> Color {
        self.text.fade(0.45)
    }
    pub fn line(&self) -> Color {
        self.text.fade(0.10)
    }
    pub fn fill(&self) -> Color {
        self.text.fade(0.075)
    }
    /// The surface under this ink is dark.
    pub fn on_dark(&self) -> bool {
        self.text.luma() > 0.5
    }
}

/// Colours that go well over photographs.
pub const SWATCHES: [u32; 8] = [0xFF6A45, 0xFFB340, 0xF7D84A, 0x5ED39A, 0x4FC3F7, 0x6A8DFF, 0xB58CFF, 0xFF7EB6];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// The one thing to do.
    Primary,
    Plain,
    /// No background until hovered.
    Ghost,
}

/// Text with a caret, for `Ui::field`.
#[derive(Clone, Default, Debug)]
pub struct TextField {
    pub text: String,
    /// Positions in characters; the selection goes from one to the other.
    pub caret: usize,
    pub anchor: usize,
    scroll: f32,
    typed_at: f64,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct FieldEvent {
    pub changed: bool,
    pub enter: bool,
    pub focused: bool,
}

impl TextField {
    pub fn new(s: &str) -> TextField {
        let n = s.chars().count();
        TextField { text: s.into(), caret: n, anchor: n, ..Default::default() }
    }

    pub fn set(&mut self, s: &str) {
        *self = TextField::new(s);
    }

    fn byte(&self, n: usize) -> usize {
        self.text.char_indices().nth(n).map_or(self.text.len(), |c| c.0)
    }

    fn len(&self) -> usize {
        self.text.chars().count()
    }

    fn selected(&self) -> (usize, usize) {
        (self.caret.min(self.anchor), self.caret.max(self.anchor))
    }

    pub fn insert(&mut self, s: &str) {
        let (a, b) = self.selected();
        self.text.replace_range(self.byte(a)..self.byte(b), s);
        self.caret = a + s.chars().count();
        self.anchor = self.caret;
    }

    fn word(&self, right: bool) -> usize {
        let c: Vec<char> = self.text.chars().collect();
        let mut i = self.caret;
        if right {
            while i < c.len() && c[i] != ' ' {
                i += 1;
            }
            while i < c.len() && c[i] == ' ' {
                i += 1;
            }
        } else {
            while i > 0 && c[i - 1] == ' ' {
                i -= 1;
            }
            while i > 0 && c[i - 1] != ' ' {
                i -= 1;
            }
        }
        i
    }

    /// Whether it used the key, and whether the text changed.
    pub fn key(&mut self, k: u16, ctrl: bool, shift: bool) -> (bool, bool) {
        let n = self.len();
        let go = |s: &mut Self, to: usize| {
            s.caret = to;
            if !shift {
                s.anchor = to;
            }
            (true, false)
        };
        match VIRTUAL_KEY(k) {
            VK_LEFT => {
                let (a, b) = self.selected();
                let to = if ctrl { self.word(false) } else if a != b && !shift { a } else { self.caret.saturating_sub(1) };
                go(self, to)
            }
            VK_RIGHT => {
                let (a, b) = self.selected();
                let to = if ctrl { self.word(true) } else if a != b && !shift { b } else { (self.caret + 1).min(n) };
                go(self, to)
            }
            VK_HOME => go(self, 0),
            VK_END => go(self, n),
            VK_BACK | VK_DELETE => {
                if self.caret == self.anchor {
                    self.anchor = match (VIRTUAL_KEY(k) == VK_BACK, ctrl) {
                        (true, true) => self.word(false),
                        (true, false) => self.caret.saturating_sub(1),
                        (false, true) => self.word(true),
                        (false, false) => (self.caret + 1).min(n),
                    };
                }
                let changed = self.caret != self.anchor;
                self.insert("");
                (true, changed)
            }
            VK_A if ctrl => {
                (self.anchor, self.caret) = (0, n);
                (true, false)
            }
            VK_C | VK_X if ctrl => {
                let (a, b) = self.selected();
                if a != b {
                    copy(&self.text[self.byte(a)..self.byte(b)]);
                    if k == VK_X.0 {
                        self.insert("");
                        return (true, true);
                    }
                }
                (true, false)
            }
            VK_V if ctrl => {
                let t: String = paste().chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
                self.insert(t.trim());
                (true, !t.is_empty())
            }
            _ => (false, false),
        }
    }
}

const UNICODE_TEXT: u32 = 13;

pub fn copy(s: &str) {
    unsafe {
        if OpenClipboard(None).is_err() {
            return;
        }
        let _ = EmptyClipboard();
        let t: Vec<u16> = s.encode_utf16().chain([0]).collect();
        if let Ok(m) = GlobalAlloc(GMEM_MOVEABLE, t.len() * 2) {
            let p = GlobalLock(m) as *mut u16;
            if !p.is_null() {
                p.copy_from_nonoverlapping(t.as_ptr(), t.len());
                let _ = GlobalUnlock(m);
                let _ = SetClipboardData(UNICODE_TEXT, Some(HANDLE(m.0))); // the clipboard owns it now
            }
        }
        let _ = CloseClipboard();
    }
}

pub fn paste() -> String {
    unsafe {
        if OpenClipboard(None).is_err() {
            return String::new();
        }
        let s = GetClipboardData(UNICODE_TEXT).ok().and_then(|h| {
            let m = HGLOBAL(h.0);
            let p = GlobalLock(m) as *const u16;
            if p.is_null() {
                return None;
            }
            let max = GlobalSize(m) / 2;
            let n = (0..max).take_while(|i| *p.add(*i) != 0).count();
            let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
            let _ = GlobalUnlock(m);
            Some(s)
        });
        let _ = CloseClipboard();
        s.unwrap_or_default()
    }
}

/// Place of a list, for `Ui::scroll`.
#[derive(Clone, Copy, Default, Debug)]
pub struct Scroll {
    pub to: f32,
}

impl Ui {
    /// Gives the keyboard to a control.
    pub fn take_focus(&mut self, id: Id) {
        self.focus = Some(id ^ self.scope);
    }

    /// Hover and press feedback shared by everything clickable. Returns the answer and the box, smaller while pressed.
    pub fn pressable(&mut self, id: Id, r: Rect) -> (Response, f32, Rect) {
        let a = self.area(id, r);
        if a.hover {
            self.hand = true;
        }
        let h = self.on(ui::id((id, "h")), a.hover || a.held);
        let p = self.spring(ui::id((id, "p")), if a.held && a.hover { 1.0 } else { 0.0 }, 0.16, 0.9);
        let d = p * (r.w.min(r.h) * 0.02).clamp(0.4, 1.5);
        (a, h, r.inset(d))
    }

    pub fn button(&mut self, id: Id, r: Rect, label: &str, glyph: &str, kind: Kind, ink: Ink) -> bool {
        let (a, h, b) = self.pressable(id, r);
        let k = (r.h / 2.0).min(10.0);
        let color = match kind {
            Kind::Primary => {
                self.c.fill(b, k, ink.accent.mix(ink.accent.ink(), h * 0.12));
                ink.accent.ink()
            }
            Kind::Plain => {
                self.c.fill(b, k, ink.text.fade(0.09 + 0.05 * h));
                ink.text
            }
            Kind::Ghost => {
                self.c.fill(b, k, ink.text.fade(0.10 * h));
                ink.text
            }
        };
        let f = Font::ui(13.0).weight(560);
        if glyph.is_empty() {
            self.c.text(label, b.pad(8.0, 0.0), &f, color, Align::Center, VAlign::Middle);
        } else if label.is_empty() {
            self.c.icon(glyph, b, 15.0, color);
        } else {
            let w = self.c.measure(label, &f, 1e4).0;
            let x = b.cx() - (w + 24.0) / 2.0;
            self.c.icon(glyph, rect(x, b.y, 16.0, b.h), 14.0, color);
            self.c.text(label, rect(x + 24.0, b.y, w + 8.0, b.h), &f, color, Align::Left, VAlign::Middle);
        }
        a.clicked
    }

    /// Width a button needs for its text.
    pub fn button_width(&self, label: &str, glyph: &str) -> f32 {
        self.c.measure(label, &Font::ui(13.0).weight(560), 1e4).0 + if glyph.is_empty() { 32.0 } else { 56.0 }
    }

    pub fn icon_button(&mut self, id: Id, r: Rect, glyph: &str, size: f32, ink: Ink) -> Response {
        let (a, h, b) = self.pressable(id, r);
        self.c.fill(b, b.w.min(b.h) / 2.0, ink.text.fade(0.11 * h));
        self.c.icon(glyph, b, size, ink.text.fade(0.78 + 0.22 * h));
        a
    }

    /// On/off. True when the user flips it.
    pub fn switch(&mut self, id: Id, r: Rect, on: bool, ink: Ink) -> bool {
        let (a, h, _) = self.pressable(id, r);
        let t = self.spring(ui::id((id, "t")), on as u8 as f32, 0.28, 0.82);
        let b = rect(r.right() - 42.0, r.cy() - 12.0, 42.0, 24.0);
        self.c.fill(b, 12.0, ink.text.fade(0.16 + 0.05 * h).mix(ink.accent, t));
        // The knob stretches while pressed, like a real one being pushed.
        let wide = self.on(ui::id((id, "w")), a.held) * 4.0;
        let x = b.x + 3.0 + t * (18.0 - wide);
        let k = rect(x, b.y + 3.0, 18.0 + wide, 18.0);
        self.c.shadow(k, 9.0, 4.0, 1.0, Color::BLACK.a(0.25));
        self.c.fill(k, 9.0, if ink.on_dark() || t > 0.5 { Color::WHITE.mix(ink.accent.ink(), t) } else { Color::WHITE });
        a.clicked
    }

    /// 0..1. The new value while the user drags it.
    pub fn slider(&mut self, id: Id, r: Rect, value: f32, ink: Ink) -> Option<f32> {
        let a = self.area(id, r);
        let (x0, w) = (r.x + 8.0, r.w - 16.0);
        let mut out = None;
        if a.held && let Some((mx, _)) = self.mouse {
            out = Some(((mx - x0) / w).clamp(0.0, 1.0));
        } else if a.hover && self.wheel != 0.0 {
            out = Some((value + self.wheel * 0.05).clamp(0.0, 1.0));
        }
        let v = out.unwrap_or(value).clamp(0.0, 1.0);
        let key = ui::id((id, "v"));
        let shown = if a.held {
            // The mark is where the finger is, and stays there when it lets go.
            self.keep(key, v);
            v
        } else {
            self.spring(key, v, 0.2, 1.0).clamp(0.0, 1.0)
        };
        let h = self.on(ui::id((id, "h")), a.hover || a.held);
        let line = rect(x0, r.cy() - 2.0, w, 4.0);
        self.c.fill(line, 2.0, ink.text.fade(0.16));
        self.c.fill(Rect { w: w * shown, ..line }, 2.0, ink.accent);
        let k = 7.0 + h * 1.5;
        let x = x0 + w * shown;
        self.c.shadow(rect(x - k, r.cy() - k, k * 2.0, k * 2.0), k, 5.0, 1.0, Color::BLACK.a(0.28));
        self.c.circle(x, r.cy(), k, Color::WHITE);
        self.c.circle(x, r.cy(), k - 3.5, ink.accent);
        out
    }

    /// One of a few options, with the mark sliding between them.
    pub fn segmented(&mut self, id: Id, r: Rect, options: &[&str], now: usize, ink: Ink) -> Option<usize> {
        self.c.fill(r, r.h / 2.0, ink.fill());
        let w = r.w / options.len().max(1) as f32;
        let x = self.spring(ui::id((id, "x")), now as f32, 0.3, 0.86);
        let thumb = rect(r.x + x * w, r.y, w, r.h).inset(3.0);
        self.c.shadow(thumb, thumb.h / 2.0, 5.0, 1.0, Color::BLACK.a(0.14));
        self.c.fill(thumb, thumb.h / 2.0, if ink.on_dark() { ink.text.fade(0.18) } else { Color::WHITE });
        let mut out = None;
        for (i, o) in options.iter().enumerate() {
            let b = rect(r.x + i as f32 * w, r.y, w, r.h);
            let (a, h, _) = self.pressable(ui::id((id, i)), b);
            let k = if i == now { 1.0 } else { 0.66 + 0.2 * h };
            self.c.text(o, b.pad(6.0, 0.0), &Font::ui(12.5).weight(if i == now { 600 } else { 450 }), ink.text.fade(k), Align::Center, VAlign::Middle);
            if a.clicked && i != now {
                out = Some(i);
            }
        }
        out
    }

    /// Any colour: a square with its shades and a strip with the hues. The new one while the user drags. `r` is the whole of it.
    pub fn color_picker(&mut self, id: Id, r: Rect, now: Color) -> Option<Color> {
        let (h0, s, v) = now.to_hsv();
        // Greys have no hue of their own: the last one stays.
        let key = ui::id((id, "hue"));
        let h = if s * v > 0.02 { h0 } else { self.spring_value(key).unwrap_or(h0) };
        self.keep(key, h);
        let strip = rect(r.x, r.bottom() - 14.0, r.w, 14.0);
        let sq = rect(r.x, r.y, r.w, r.h - 24.0);
        self.c.fill(sq, 8.0, Paint::across(sq, Color::WHITE, Color::from_hsv(h, 1.0, 1.0)));
        self.c.fill(sq, 8.0, Paint::down(sq, Color::BLACK.a(0.0), Color::BLACK));
        let hues = (0..=6).map(|i| (i as f32 / 6.0, Color::from_hsv(i as f32 / 6.0, 1.0, 1.0))).collect();
        self.c.fill(strip, 7.0, Paint::Linear((strip.x, 0.0), (strip.right(), 0.0), hues));
        let mut out = None;
        let a = self.area(ui::id((id, "sq")), sq);
        if a.held && let Some((x, y)) = self.mouse {
            out = Some(Color::from_hsv(h, ((x - sq.x) / sq.w).clamp(0.0, 1.0), 1.0 - ((y - sq.y) / sq.h).clamp(0.0, 1.0)));
        }
        let b = self.area(ui::id((id, "strip")), strip);
        if b.held && let Some((x, _)) = self.mouse {
            let h = ((x - strip.x) / strip.w).clamp(0.0, 0.999);
            self.keep(key, h);
            out = Some(Color::from_hsv(h, s.max(0.05), v.max(0.05)));
        }
        for (x, y, c) in [(sq.x + s * sq.w, sq.y + (1.0 - v) * sq.h, now), (strip.x + h * strip.w, strip.cy(), Color::from_hsv(h, 1.0, 1.0))] {
            self.c.circle(x, y, 9.0, Color::BLACK.a(0.25));
            self.c.circle(x, y, 8.0, Color::WHITE);
            self.c.circle(x, y, 5.5, c);
        }
        out
    }

    /// A row of colours to pick from, `None` = the automatic one (drawn as `auto`), and at the end any other: it opens the
    /// palette below. Returns what was chosen and the height used.
    pub fn swatches(&mut self, id: Id, r: Rect, list: &[Option<Color>], now: Option<Color>, auto: Color, open: &mut bool, ink: Ink) -> (Option<Option<Color>>, f32) {
        let mut out = None;
        let step = (r.w / (list.len() + 1) as f32).min(36.0);
        let spot = |i: usize| rect(r.x + i as f32 * step, r.y, step, 30.0);
        for (i, c) in list.iter().enumerate() {
            let b = spot(i);
            let (a, h, _) = self.pressable(ui::id((id, i)), b);
            let (k, on) = (9.5 + 1.5 * h, *c == now);
            self.c.circle(b.cx(), b.cy(), k, c.unwrap_or(auto));
            if c.is_none() {
                self.c.text("A", b, &Font::ui(11.0).weight(700), auto.ink(), Align::Center, VAlign::Middle);
            }
            self.c.ring(b.cx(), b.cy(), k + if on { 3.0 } else { 0.0 }, if on { 2.0 } else { 1.0 }, if on { ink.accent } else { ink.text.fade(0.22) });
            if a.clicked {
                out = Some(*c);
            }
        }
        let b = spot(list.len());
        let (a, h, _) = self.pressable(ui::id((id, "any")), b);
        let own = now.filter(|n| !list.contains(&Some(*n)));
        for i in 0..24 {
            self.c.arc(b.cx(), b.cy(), 8.0 + h, i as f32 * 15.0, 16.0, 4.5, Color::from_hsv(i as f32 / 24.0, 0.8, 1.0));
        }
        self.c.circle(b.cx(), b.cy(), 5.5, own.unwrap_or(Color::CLEAR));
        if *open || own.is_some() {
            self.c.ring(b.cx(), b.cy(), 13.0, 2.0, ink.accent);
        }
        if a.clicked {
            *open = !*open;
        }
        if !*open {
            return (out, 30.0);
        }
        if let Some(c) = self.color_picker(ui::id((id, "picker")), rect(r.x, r.y + 40.0, r.w.min(330.0), 150.0), now.unwrap_or(auto)) {
            out = Some(Some(c));
        }
        (out, 194.0)
    }

    /// Editable line. The caller draws the box; this draws the text, the caret and the selection.
    pub fn field(&mut self, id: Id, r: Rect, f: &mut TextField, hint: &str, font: &Font, ink: Ink) -> FieldEvent {
        let a = self.area(id, r);
        let mut e = FieldEvent::default();
        if a.held && self.focus != Some(id ^ self.scope) {
            self.focus = Some(id ^ self.scope);
        }
        e.focused = self.focus == Some(id ^ self.scope);
        let place = |s: &Ui, f: &TextField, n: usize| s.c.measure(&f.text[..f.byte(n)], font, 1e5).0;
        if a.held && let Some((mx, _)) = self.mouse {
            let x = mx - r.x + f.scroll;
            let n = (0..=f.len()).min_by(|a, b| (place(self, f, *a) - x).abs().total_cmp(&(place(self, f, *b) - x).abs())).unwrap_or(0);
            if (self.press.0 - mx).abs() < 2.0 {
                f.anchor = n;
            }
            f.caret = n;
            f.typed_at = self.time;
        }
        if a.double {
            (f.anchor, f.caret) = (0, f.len());
        }
        if e.focused {
            for (k, ctrl, shift, alt) in self.keys.clone() {
                if k == VK_RETURN.0 {
                    e.enter = true;
                } else if !alt || ctrl {
                    let (used, changed) = f.key(k, ctrl, shift);
                    e.changed |= changed;
                    if used {
                        f.typed_at = self.time;
                    }
                }
            }
            if !self.typed.is_empty() {
                let s: String = self.typed.iter().collect();
                f.insert(&s);
                f.typed_at = self.time;
                e.changed = true;
            }
        }
        let x = place(self, f, f.caret);
        f.scroll = f.scroll.clamp((x - r.w + 4.0).max(0.0), x.max(0.0));
        self.clip(r);
        if f.text.is_empty() {
            self.c.text(hint, r, font, ink.faint(), Align::Left, VAlign::Middle);
        }
        let (s0, s1) = f.selected();
        if e.focused && s0 != s1 {
            let (x0, x1) = (place(self, f, s0), place(self, f, s1));
            self.c.fill(rect(r.x + x0 - f.scroll, r.cy() - font.size * 0.75, x1 - x0, font.size * 1.5), 3.0, ink.accent.fade(0.45));
        }
        self.c.text(&f.text, rect(r.x - f.scroll, r.y, 1e4, r.h), font, ink.text, Align::Left, VAlign::Middle);
        if e.focused && self.window_focus {
            let since = self.time - f.typed_at;
            if since % 1.06 < 0.53 {
                self.c.fill(rect(r.x + x - f.scroll, r.cy() - font.size * 0.62, 1.5, font.size * 1.24), 0.75, ink.accent);
            }
            self.after((0.53 - since % 0.53) as f32 + 0.01);
        }
        self.unclip();
        e
    }

    /// Moves a list with the wheel and draws its thin bar. Returns how far down it is. Call it after drawing the list.
    pub fn scroll(&mut self, id: Id, view: Rect, content: f32, s: &mut Scroll, ink: Ink) -> f32 {
        let max = (content - view.h).max(0.0);
        let over = self.mouse.is_some_and(|(x, y)| view.contains(x, y));
        if over && self.wheel != 0.0 {
            s.to -= self.wheel * 96.0;
            self.wheel = 0.0;
        }
        s.to = s.to.clamp(0.0, max);
        let y = self.spring(ui::id((id, "y")), s.to, 0.22, 1.0);
        if max > 0.0 {
            let track = rect(view.right() - 10.0, view.y + 4.0, 10.0, view.h - 8.0);
            let len = (track.h * view.h / content).max(28.0);
            let a = self.area(ui::id((id, "bar")), track);
            if a.held && let Some((_, my)) = self.mouse {
                s.to = ((my - track.y - len / 2.0) / (track.h - len)).clamp(0.0, 1.0) * max;
                self.animate();
            }
            let seen = self.on(ui::id((id, "seen")), over || a.held);
            let wide = self.on(ui::id((id, "wide")), a.hover || a.held);
            let w = 3.0 + wide * 3.0;
            let thumb = rect(view.right() - 2.0 - w, track.y + (track.h - len) * (y / max), w, len);
            self.c.fill(thumb, w / 2.0, ink.text.fade(0.28 * seen + 0.14 * wide));
        }
        y
    }

    /// How far down a list is, before drawing it.
    pub fn scrolled(&mut self, id: Id, s: &Scroll) -> f32 {
        self.spring_value(ui::id((id, "y"))).unwrap_or(s.to)
    }
}

#[test]
fn typing_moves_and_replaces() {
    let mut f = TextField::new("hola año");
    f.key(VK_BACK.0, true, false);
    assert_eq!((f.text.as_str(), f.caret), ("hola ", 5));
    f.insert("ñu");
    f.key(VK_LEFT.0, false, true);
    f.insert("andú");
    assert_eq!((f.text.as_str(), f.caret), ("hola ñandú", 10));
    f.key(VK_HOME.0, false, false);
    f.key(VK_RIGHT.0, true, true);
    f.key(VK_DELETE.0, false, false);
    assert_eq!((f.text.as_str(), f.caret), ("ñandú", 0));
}
