//! What opens from the top bar of a desktop: today (notifications, calendar and weather) and every window at once.
use super::*;
use crate::popup::Panel;
use crate::sys::notes::{self, Note};
use crate::preview;
use std::collections::HashMap;
use velvet_art::{Clock, epoch_day, month_days, widgets::weather_icon};
use velvet_gfx::controls::Scroll;
use velvet_gfx::{Image, canvas::Paint};

/// A loose card of the material of the desktop.
fn card(ui: &mut Ui, s: &Style, r: Rect, k: f32) -> Ink {
    let t = if s.velvet {
        ui.c.shadow(r, k, 18.0, 5.0, Color::BLACK.a(0.25));
        ui.c.fill(r, k, s.base);
        s.base.ink()
    } else {
        ui.c.glass(r, k, &skin::piece_on_veil(s.solid))
    };
    Ink::new(t, s.accent)
}

// ---------- Today ----------

/// A notification with its icon as a picture.
#[derive(Clone)]
pub struct Shown {
    pub number: u32,
    pub app: String,
    pub id: String,
    pub title: String,
    pub body: String,
    pub icon: Option<Image>,
    /// How long ago.
    pub minutes: i64,
}

thread_local! {
    static NOTES: RefCell<Vec<Shown>> = Default::default();
}

pub struct Today {
    style: Style,
    height: f32,
    month: (i32, u32),
    scroll: Scroll,
}

const WIDE: f32 = 344.0;
const GAP: f32 = 10.0;
const NOTE: f32 = 82.0;

fn ago(m: i64) -> String {
    match m {
        ..1 => "ahora".into(),
        1..60 => format!("hace {m} min"),
        60..1440 => format!("hace {} h", m / 60),
        _ => format!("hace {} d", m / 1440),
    }
}

impl Today {
    pub fn new(style: Style, height: f32) -> Today {
        let c = world::clock();
        Today { style, height, month: (c.year, c.month), scroll: Scroll::default() }
    }

    /// Invented ones, for pictures.
    pub fn sample(list: Vec<Shown>) {
        NOTES.with(|n| *n.borrow_mut() = list);
    }

    fn weeks(&self) -> f32 {
        let (y, m) = self.month;
        (((epoch_day(y, m, 1) + 3).rem_euclid(7) as u32 + month_days(y, m) - 1) / 7 + 1) as f32
    }

    /// Calendar and weather, which are always whole.
    fn below(&self) -> f32 {
        88.0 + self.weeks() * 31.0 + if world::read(|d| d.weather.is_some()) { 112.0 + GAP } else { 0.0 }
    }

    fn list(&self) -> f32 {
        let n = NOTES.with(|n| n.borrow().len()) as f32;
        (if n == 0.0 { 56.0 } else { 34.0 + n * (NOTE + 8.0) - 8.0 }).min(self.height - self.below() - GAP).max(56.0)
    }

    fn notes(&mut self, ui: &mut Ui, mut r: Rect) {
        let all = NOTES.with(|n| n.borrow().clone());
        if all.is_empty() {
            let ink = card(ui, &self.style, r, 18.0);
            return ui.c.text("No hay avisos nuevos", r, &Font::ui(13.0).weight(560), ink.soft(), Align::Center, VAlign::Middle);
        }
        let head = r.cut_top(34.0);
        let b = rect(head.right() - 92.0, head.y, 92.0, 26.0);
        let t = rect(head.x, head.y, 78.0, 26.0);
        let ink = card(ui, &self.style, t, 13.0);
        ui.c.text("Avisos", t, &Font::ui(13.0).weight(650), ink.text, Align::Center, VAlign::Middle);
        let (a, h, b) = ui.pressable(ui::id("clear"), b);
        let ink = card(ui, &self.style, b, 13.0);
        ui.c.fill(b, 13.0, ink.text.fade(0.10 * h));
        ui.c.text("Borrar todo", b, &Font::ui(12.0).weight(560), ink.text, Align::Center, VAlign::Middle);
        if a.clicked {
            notes::remove(all.iter().map(|n| n.number).collect());
            NOTES.with(|n| n.borrow_mut().clear());
        }
        let id = ui::id("notes");
        let dy = ui.scrolled(id, &self.scroll);
        // Room at the sides for the shadows.
        let view = rect(r.x - 20.0, r.y, r.w + 40.0, r.h);
        ui.clip(view);
        for (i, n) in all.iter().enumerate() {
            let c = rect(r.x, r.y + i as f32 * (NOTE + 8.0) - dy, r.w, NOTE);
            if c.bottom() < r.y || c.y > r.bottom() {
                continue;
            }
            let key = ui::id(("note", n.number));
            let (a, h, c) = ui.pressable(key, c);
            let ink = card(ui, &self.style, c, 18.0);
            ui.c.fill(c, 18.0, ink.text.fade(0.06 * h));
            let ic = rect(c.x + 12.0, c.y + 12.0, 34.0, 34.0);
            match &n.icon {
                Some(img) => ui.c.cover(img, ic, 8.0, 1.0),
                None => bar::letter(ui, ic, &n.app, ink.text),
            }
            let (x, w) = (ic.right() + 11.0, c.right() - ic.right() - 23.0);
            ui.c.text(&n.app, rect(x, c.y + 9.0, w - 72.0, 15.0), &Font::ui(11.0).weight(550), ink.soft(), Align::Left, VAlign::Middle);
            ui.c.text(&n.title, rect(x, c.y + 25.0, w, 18.0), &Font::ui(13.0).weight(650), ink.text, Align::Left, VAlign::Middle);
            ui.c.text(&n.body, rect(x, c.y + 43.0, w, 32.0), &Font::ui(12.0).wrap(), ink.text.fade(0.85), Align::Left, VAlign::Top);
            let xr = rect(c.right() - 30.0, c.y + 5.0, 24.0, 24.0);
            let over = ui.on(ui::id((key, "over")), a.hover || ui.mouse.is_some_and(|(mx, my)| c.contains(mx, my)));
            ui.c.text(&ago(n.minutes), rect(x, c.y + 9.0, w, 15.0), &Font::ui(11.0), ink.soft().fade(1.0 - over), Align::Right, VAlign::Middle);
            let close = ui.area(ui::id((key, "x")), xr);
            ui.c.circle(xr.cx(), xr.cy(), 10.0, ink.text.fade(over * if close.hover { 0.24 } else { 0.13 }));
            ui.c.icon("\u{E8BB}", xr, 8.0, ink.text.fade(over));
            if close.clicked || a.clicked {
                let (number, app) = (n.number, n.id.clone());
                notes::remove(vec![number]);
                NOTES.with(|n| n.borrow_mut().retain(|n| n.number != number));
                if !close.clicked {
                    window::timer(0, false, move || {
                        popup::close_all();
                        if !app.is_empty() {
                            apps::launch(&format!("shell:AppsFolder\\{app}"));
                        }
                    });
                }
            }
        }
        ui.unclip();
        let text = if self.style.velvet {
            self.style.base.ink()
        } else if ui.c.glass_face(r, &GlassStyle::REGULAR) == velvet_gfx::Face::Light {
            Color::BLACK
        } else {
            Color::WHITE
        };
        let ink = Ink::new(text, self.style.accent);
        ui.scroll(id, r, all.len() as f32 * (NOTE + 8.0) - 8.0, &mut self.scroll, ink);
    }

    fn calendar(&mut self, ui: &mut Ui, r: Rect) {
        let ink = card(ui, &self.style, r, 22.0);
        let (y, m) = self.month;
        let c = world::clock();
        let b = r.inset(14.0);
        let title = format!("{} {y}", Clock::MONTHS[m as usize - 1]);
        let (a, _, t) = ui.pressable(ui::id("month"), rect(b.x + 4.0, b.y, b.w - 80.0, 28.0));
        ui.c.text(&(title[..1].to_uppercase() + &title[1..]), t, &Font::ui(15.0).weight(680), ink.text, Align::Left, VAlign::Middle);
        if a.clicked {
            self.month = (c.year, c.month);
        }
        for (i, (g, d)) in [("\u{E76B}", -1i32), ("\u{E76C}", 1)].into_iter().enumerate() {
            if ui.icon_button(ui::id(("month", i)), rect(b.right() - 60.0 + i as f32 * 32.0, b.y, 28.0, 28.0), g, 11.0, ink).clicked {
                let n = y * 12 + m as i32 - 1 + d;
                self.month = (n.div_euclid(12), n.rem_euclid(12) as u32 + 1);
            }
        }
        let w = b.w / 7.0;
        for (i, d) in ["L", "M", "X", "J", "V", "S", "D"].into_iter().enumerate() {
            ui.c.text(d, rect(b.x + i as f32 * w, b.y + 34.0, w, 22.0), &Font::ui(11.0).weight(600), if i > 4 { ink.faint() } else { ink.soft() }, Align::Center, VAlign::Middle);
        }
        let first = (epoch_day(y, m, 1) + 3).rem_euclid(7) as u32;
        for d in 1..=month_days(y, m) {
            let i = first + d - 1;
            let q = rect(b.x + (i % 7) as f32 * w, b.y + 58.0 + (i / 7) as f32 * 31.0, w, 31.0);
            let today = (y, m, d) == (c.year, c.month, c.day);
            if today {
                ui.c.circle(q.cx(), q.cy(), 14.0, ink.accent);
            }
            let t = if today { ink.accent.ink() } else if i % 7 > 4 { ink.soft() } else { ink.text };
            ui.c.text(&d.to_string(), q, &Font::ui(13.0).weight(if today { 700 } else { 480 }), t, Align::Center, VAlign::Middle);
        }
    }

    fn weather(&self, ui: &mut Ui, r: Rect) {
        let Some(w) = world::read(|d| d.weather.clone()) else { return };
        let ink = card(ui, &self.style, r, 22.0);
        let sun = Color::hex(if ink.on_dark() { 0xFFD25A } else { 0xF2A100 });
        weather_icon(&ui.c, w.code, w.day, r.x + 38.0, r.y + 36.0, 1.35, ink.text, sun);
        ui.c.text(&format!("{:.0}°", w.temp), rect(r.x + 68.0, r.y + 12.0, 90.0, 40.0), &Font::ui(30.0).weight(600), ink.text, Align::Left, VAlign::Middle);
        ui.c.text(&w.city, rect(r.x + 140.0, r.y + 14.0, r.w - 156.0, 19.0), &Font::ui(13.0).weight(620), ink.text, Align::Right, VAlign::Middle);
        ui.c.text(&format!("Máx. {:.0}°   Mín. {:.0}°", w.max, w.min), rect(r.x + 140.0, r.y + 33.0, r.w - 156.0, 16.0), &Font::ui(11.5), ink.soft(), Align::Right, VAlign::Middle);
        let n = w.hours.len().min(6);
        let cw = (r.w - 20.0) / n.max(1) as f32;
        for (i, (h, t, _)) in w.hours.iter().take(n).enumerate() {
            let x = r.x + 10.0 + i as f32 * cw;
            ui.c.text(&format!("{h}:00"), rect(x, r.y + 64.0, cw, 15.0), &Font::ui(11.0), ink.soft(), Align::Center, VAlign::Middle);
            ui.c.text(&format!("{t:.0}°"), rect(x, r.y + 80.0, cw, 18.0), &Font::ui(13.0).weight(600), ink.text, Align::Center, VAlign::Middle);
        }
    }
}

impl Panel for Today {
    fn veil(&self) -> bool {
        !self.style.velvet
    }

    fn size(&mut self, _: &mut Ui) -> (f32, f32) {
        (WIDE, (self.list() + GAP + self.below()).min(self.height))
    }

    fn paint(&mut self, ui: &mut Ui, mut r: Rect, _: &Skin) {
        let list = r.cut_top(self.list());
        self.notes(ui, list);
        r.cut_top(GAP);
        let cal = r.cut_top(88.0 + self.weeks() * 31.0);
        self.calendar(ui, cal);
        if r.h > 60.0 {
            r.cut_top(GAP);
            self.weather(ui, r);
        }
    }
}

pub fn today(place: Place) {
    let Some(style) = style() else { return };
    let Some(mon) = skin::monitor_at(place.anchor.cx(), place.anchor.cy()) else { return };
    notes::all(|v| {
        let list = v
            .into_iter()
            .map(|(number, minutes, n): (u32, i64, Note)| Shown { number, minutes, app: n.app, id: n.id, title: n.title, body: n.body, icon: n.icon.and_then(|p| Image::from_pixels(&crate::gpu(), &p).ok()) })
            .collect();
        NOTES.with(|n| *n.borrow_mut() = list);
        popup::redraw_all();
    });
    popup::toggle("today", place, style.skin(), Box::new(Today::new(style, mon.work.h / mon.scale - 20.0)));
}

// ---------- Every window ----------

#[derive(Clone)]
pub struct Tile {
    pub hwnd: isize,
    pub title: String,
    /// For `apps::icon`.
    pub icon: String,
    /// Where it really is, in the coordinates of the screen it is shown on.
    pub from: Rect,
}

pub enum Go {
    Away,
    To(isize),
    /// What the top bar calls it: `space:1`, `space:+`.
    Space(String),
}

pub struct Overview {
    style: Style,
    pub spaces: (usize, usize),
    tiles: Vec<Tile>,
    at: Option<usize>,
}

/// Rows of windows, all at the same scale: the biggest that fits.
fn arrange(r: &[Rect], area: Rect) -> Vec<Rect> {
    const G: f32 = 38.0;
    let mut order: Vec<usize> = (0..r.len()).collect();
    order.sort_by(|a, b| r[*a].cy().total_cmp(&r[*b].cy()));
    let lay = |rows: usize| {
        let mut rows: Vec<Vec<usize>> = order.chunks(r.len().div_ceil(rows)).map(|c| c.to_vec()).collect();
        rows.iter_mut().for_each(|c| c.sort_by(|a, b| r[*a].cx().total_cmp(&r[*b].cx())));
        let wide = rows.iter().map(|c| (area.w - G * (c.len() - 1) as f32) / c.iter().map(|i| r[*i].w).sum::<f32>()).fold(0.8, f32::min);
        let tall: f32 = rows.iter().map(|c| c.iter().map(|i| r[*i].h).fold(0.0, f32::max)).sum();
        (wide.min((area.h - G * (rows.len() - 1) as f32) / tall), rows)
    };
    let Some((k, rows)) = (1..=r.len()).map(lay).max_by(|a, b| a.0.total_cmp(&b.0)) else { return vec![] };
    let high = |c: &[usize]| c.iter().map(|i| r[*i].h).fold(0.0, f32::max) * k;
    let mut out = vec![Rect::default(); r.len()];
    let mut y = area.cy() - (rows.iter().map(|c| high(c)).sum::<f32>() + G * (rows.len() - 1) as f32) / 2.0;
    for c in &rows {
        let h = high(c);
        let mut x = area.cx() - (c.iter().map(|i| r[*i].w * k).sum::<f32>() + G * (c.len() - 1) as f32) / 2.0;
        for i in c {
            out[*i] = rect(x, y + (h - r[*i].h * k) / 2.0, r[*i].w * k, r[*i].h * k);
            x += r[*i].w * k + G;
        }
        y += h + G;
    }
    out
}

impl Overview {
    pub fn new(style: Style, spaces: (usize, usize), tiles: Vec<Tile>) -> Overview {
        Overview { style, spaces, tiles, at: None }
    }

    pub fn paint(&mut self, ui: &mut Ui) -> Option<Go> {
        let full = ui.c.bounds();
        let g = self.style.glass(0.22);
        let text = ui.c.glass(full.inset(-60.0), 0.0, &GlassStyle { refraction: 0.0, rim: 0.0, hairline: 0.0, specular: 0.0, ..g });
        let ink = Ink::new(text, self.style.accent);
        let ground = ui.area(ui::id("ground"), full);
        let mut go = None;
        // The windows come from where they are.
        let t = ui.spring_from(ui::id("in"), 0.0, 1.0, 0.42, 0.9);

        // The desktops.
        let (cw, ch) = (152.0, 152.0 * full.h / full.w);
        let n = self.spaces.0;
        let x0 = full.cx() - (n as f32 * (cw + 18.0) + 44.0) / 2.0;
        let y0 = 24.0 - 40.0 * (1.0 - t);
        for i in 0..n {
            let c = rect(x0 + i as f32 * (cw + 18.0), y0, cw, ch);
            let (a, h, c) = ui.pressable(ui::id(("space", i)), c);
            let here = i == self.spaces.1;
            ui.c.fill(c, 10.0, ink.text.fade(0.13 + 0.07 * h));
            if here {
                // Its windows, where they are.
                let k = c.w / full.w;
                ui.c.layer_round(c, 10.0, 1.0);
                for w in &self.tiles {
                    let m = rect(c.x + w.from.x * k, c.y + w.from.y * k, w.from.w * k, w.from.h * k);
                    match preview::shot(w.hwnd) {
                        Some(s) => ui.c.cover(&s, m, 2.0, 1.0),
                        None => ui.c.fill(m, 2.0, ink.text.fade(0.3)),
                    }
                }
                ui.c.unlayer();
                ui.c.stroke(c.inset(-2.0), 12.0, 2.5, ink.accent);
            } else {
                ui.c.icon("\u{E7F4}", c, 22.0, ink.faint());
            }
            ui.c.text(&format!("Escritorio {}", i + 1), rect(c.x, c.bottom() + 5.0, c.w, 20.0), &Font::ui(12.5).weight(if here { 650 } else { 480 }), ink.text, Align::Center, VAlign::Middle);
            if a.clicked {
                go = Some(if here { Go::Away } else { Go::Space(format!("space:{i}")) });
            }
        }
        let p = rect(x0 + n as f32 * (cw + 18.0), y0 + ch / 2.0 - 22.0, 44.0, 44.0);
        ui.c.fill(p, 22.0, ink.text.fade(0.10));
        if ui.icon_button(ui::id("plus"), p, "\u{E710}", 15.0, ink).clicked {
            go = Some(Go::Space("space:+".into()));
        }

        let area = rect(60.0, 24.0 + ch + 62.0, full.w - 120.0, full.h - ch - 62.0 - 24.0 - 76.0);
        let slots = arrange(&self.tiles.iter().map(|t| t.from).collect::<Vec<_>>(), area);
        if self.tiles.is_empty() {
            ui.c.text("No hay ventanas abiertas en este escritorio", area, &Font::ui(17.0), ink.soft(), Align::Center, VAlign::Middle);
        }
        let n = self.tiles.len();
        if n > 0 {
            for (k, by) in [(VK_RIGHT, 1), (VK_DOWN, 1), (VK_TAB, 1), (VK_LEFT, n - 1), (VK_UP, n - 1)] {
                if ui.key(k.0) {
                    self.at = Some(self.at.map_or(0, |a| (a + by) % n));
                }
            }
        }
        let mut gone = None;
        for (i, w) in self.tiles.iter().enumerate() {
            let (f, s) = (w.from, slots[i]);
            let mix = |a: f32, b: f32| a + (b - a) * t;
            let r = rect(mix(f.x, s.x), mix(f.y, s.y), mix(f.w, s.w), mix(f.h, s.h));
            let id = ui::id(("tile", w.hwnd));
            let a = ui.area(id, r);
            let on = ui.on(ui::id((id, "on")), a.hover || self.at == Some(i));
            let r = r.inset(-5.0 * on);
            ui.c.shadow(r, 10.0, 20.0, 7.0, Color::BLACK.a(0.34));
            match preview::shot(w.hwnd) {
                Some(s) => ui.c.cover(&s, r, 10.0, 1.0),
                None => ui.c.fill(r, 10.0, Paint::down(r, Color::hex(0x3A3D46), Color::hex(0x26282F))),
            }
            ui.c.stroke(r.inset(-2.5), 12.5, 3.0, ink.accent.fade(on));
            let b = rect(r.cx() - 21.0, r.bottom() - 21.0, 42.0, 42.0);
            if let Some(img) = apps::icon(&w.icon) {
                ui.c.layer(None, t.clamp(0.0, 1.0));
                ui.c.image(&img, b, 1.0);
                ui.c.unlayer();
            }
            ui.c.text(&w.title, rect(r.x - 10.0, b.bottom() - 2.0, r.w + 20.0, 20.0), &Font::ui(12.5).weight(600), ink.text.fade(on), Align::Center, VAlign::Middle);
            let x = rect(r.x - 9.0, r.y - 9.0, 24.0, 24.0);
            let c = ui.area(ui::id((id, "x")), x);
            let show = ui.on(ui::id((id, "xo")), a.hover || c.hover);
            ui.c.circle(x.cx(), x.cy(), 12.0, Color::hex(0x2A2C33).mix(Color::hex(0xE5484D), c.hover as u8 as f32).fade(show));
            ui.c.icon("\u{E8BB}", x, 9.0, Color::WHITE.fade(show));
            if c.clicked || a.middle {
                gone = Some(i);
            } else if a.clicked || (self.at == Some(i) && ui.key(VK_RETURN.0)) {
                go = Some(Go::To(w.hwnd));
            }
        }
        if let Some(i) = gone {
            tasks::close(self.tiles.remove(i).hwnd);
            self.at = None;
        }
        if go.is_none() && (ground.clicked || ui.key(VK_ESCAPE.0)) {
            go = Some(Go::Away);
        }
        go
    }
}

pub(super) struct OverviewView(pub Overview);

impl View for OverviewView {
    fn paint(&mut self, ui: &mut Ui, win: &Window) {
        skin::wall(ui, win);
        self.0.spaces = SPACES.get();
        let Some(go) = self.0.paint(ui) else { return };
        window::timer(0, false, move || {
            close_grid();
            match &go {
                Go::Away => {}
                Go::To(h) => tasks::activate(*h),
                Go::Space(s) => press(s, Place { anchor: Rect::default(), edge: 1, gap: 0.0 }, 0, ""),
            }
        });
    }

    fn message(&mut self, win: &Window, msg: u32, w: WPARAM, _: LPARAM) -> Option<isize> {
        if msg == WM_ACTIVATE && (w.0 & 0xFFFF) as u32 == WA_INACTIVE && win.is_shown() {
            window::timer(0, false, close_grid);
        }
        None
    }
}

/// Every window of this desktop at once.
pub fn overview() {
    let Some((style, mon)) = LIVE.with(|l| l.borrow().as_ref().map(|l| (l.style, l.mon.clone()))) else { return };
    if GRID.with(|g| g.borrow().is_some()) {
        return close_grid();
    }
    popup::close_all();
    let icons: HashMap<isize, String> = tasks::all().iter().flat_map(|t| t.windows.iter().map(|w| (w.hwnd, t.icon.clone()))).collect();
    let tiles: Vec<Tile> = tasks::all()
        .iter()
        .flat_map(|t| t.windows.iter().filter(|w| !w.minimized))
        .filter_map(|w| {
            let f = crate::wins::frame(HWND(w.hwnd as _));
            let s = mon.scale;
            (f.w > 40.0 && f.h > 40.0 && mon.rect.contains(f.cx(), f.cy()))
                .then(|| Tile { hwnd: w.hwnd, title: w.title.clone(), icon: icons[&w.hwnd].clone(), from: rect((f.x - mon.rect.x) / s, (f.y - mon.rect.y) / s, f.w / s, f.h / s) })
        })
        .collect();
    let list = tiles.iter().map(|t| t.hwnd).collect();
    // Opens with the pictures already taken, unless some program is slow to answer.
    preview::shoot_all(list, (mon.rect.w * 0.5, mon.rect.h * 0.5), move || {
        if GRID.with(|g| g.borrow().is_none()) {
            cover("Ventanas", &mon, 1.0, Box::new(OverviewView(Overview::new(style, SPACES.get(), tiles))));
        }
    });
}

#[test]
fn windows_fit_without_touching() {
    let area = rect(60.0, 170.0, 1400.0, 600.0);
    for n in 0..14 {
        let v: Vec<Rect> = (0..n).map(|i| rect(i as f32 * 90.0, (i * 37 % 300) as f32, 300.0 + (i * 211 % 900) as f32, 200.0 + (i * 97 % 500) as f32)).collect();
        let out = arrange(&v, area);
        for (i, a) in out.iter().enumerate() {
            assert!(a.x >= area.x - 0.5 && a.right() <= area.right() + 0.5 && a.y >= area.y - 0.5 && a.bottom() <= area.bottom() + 0.5, "{n}: {a:?}");
            assert!((a.w / a.h - v[i].w / v[i].h).abs() < 0.01);
            assert!(out[..i].iter().all(|b| a.x >= b.right() || b.x >= a.right() || a.y >= b.bottom() || b.y >= a.bottom()), "{n}: {i}");
        }
    }
}
