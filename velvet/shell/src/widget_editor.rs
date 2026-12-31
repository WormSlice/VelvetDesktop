//! The panel that makes a widget one's own: what it says, its colours, its size. Every change is seen at once.
use crate::popup::{self, Panel, Place};
use crate::skin::Skin;
use crate::sys::files::{self, What};
use crate::widgets::{self, SCALE};
use crate::{apps, find, world};
use std::collections::HashMap;
use velvet_art::widgets::{self as art, Design, Field};
use velvet_art::{Clock, epoch_day, month_days};
use velvet_core::widgets::Placed;
use velvet_gfx::controls::{Ink, Kind, Scroll, TextField};
use velvet_gfx::window;
use velvet_gfx::{Align, Color, Font, Rect, Ui, VAlign, rect, ui};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_BACK, VK_DOWN, VK_UP};

const NAME: &str = "widget";
const W: f32 = 330.0;
const TALLEST: f32 = 640.0;
/// Colours that go well over photographs.
pub const SWATCHES: [u32; 9] = [0xFF6A45, 0xFFB340, 0xF7D84A, 0x5ED39A, 0x4FC3F7, 0x6A8DFF, 0xB58CFF, 0xFF7EB6, 0xE0453A];

pub struct Editor {
    uid: u64,
    p: Placed,
    d: &'static Design,
    /// The text of each option, one per line.
    lines: HashMap<&'static str, Vec<TextField>>,
    /// Which colour has its palette open.
    palette: Option<&'static str>,
    /// Month on show in the calendar.
    month: (i32, u32),
    search: TextField,
    scroll: Scroll,
    /// Height of everything, known after the first paint.
    tall: f32,
    focus: Option<(&'static str, usize)>,
}

pub fn open(uid: u64) {
    let Some(e) = Editor::new(uid) else { return };
    let list = crate::monitors::all();
    let Some(m) = list.get(e.p.monitor).or(list.first()) else { return };
    let (w, h) = (e.d.size.0 * e.p.scale * m.scale, e.d.size.1 * e.p.scale * m.scale);
    let (cx, cy) = (m.rect.x + e.p.x * m.rect.w, m.rect.y + e.p.y * m.rect.h);
    // On the side with more room.
    let edge = if cx < m.rect.cx() { 0 } else { 2 };
    popup::close_all();
    popup::open(NAME, Place { anchor: rect(cx - w / 2.0, cy - h / 2.0, w, h), edge, gap: 18.0 }, Skin::glass(0.86, None), Box::new(e), true);
}

pub fn close() {
    if popup::is_open(NAME) {
        popup::close(NAME);
    }
}

fn parse_date(s: &str) -> Option<(i32, u32, u32)> {
    let mut p = s.split('-').map(|n| n.parse().ok());
    Some((p.next()??, p.next()?? as u32, p.next()?? as u32))
}

impl Editor {
    pub fn new(uid: u64) -> Option<Editor> {
        let p = widgets::get(uid)?;
        Self::of(p, world::clock())
    }

    pub fn of(p: Placed, now: Clock) -> Option<Editor> {
        let d = art::find(&p.id)?;
        let mut lines = HashMap::new();
        for o in d.opts {
            let v = p.opt(o.key);
            match o.field {
                Field::Text => {
                    lines.insert(o.key, vec![TextField::new(v)]);
                }
                Field::Long => {
                    // A finished thing starts with "+" in the file.
                    let mut l: Vec<TextField> = v.lines().map(|l| TextField::new(&l.strip_prefix('+').map_or(l.to_owned(), |s| format!("✓ {s}")))).collect();
                    if l.is_empty() {
                        l.push(TextField::default());
                    }
                    lines.insert(o.key, l);
                }
                _ => {}
            }
        }
        let month = parse_date(p.opt("date")).map_or((now.year, now.month), |d| (d.0, d.1));
        let first = d.opts.iter().find(|o| matches!(o.field, Field::Text | Field::Long)).map(|o| (o.key, 0));
        Some(Editor { uid: p.uid, p, d, lines, palette: None, month, search: TextField::default(), scroll: Scroll::default(), tall: 300.0, focus: first })
    }

    fn set(&mut self, key: &str, v: String) {
        if v.is_empty() {
            self.p.options.remove(key);
        } else {
            self.p.options.insert(key.into(), v);
        }
        self.apply();
    }

    fn apply(&mut self) {
        // What is not edited here (its place, a finished task) stays as it is now.
        let p = self.p.clone();
        let keys: Vec<&str> = self.d.opts.iter().map(|o| o.key).chain(["accent", "shadow"]).collect();
        widgets::change(self.uid, move |w| {
            (w.color, w.scale, w.opacity, w.rotation, w.locked) = (p.color, p.scale, p.opacity, p.rotation, p.locked);
            for k in keys {
                match p.options.get(k) {
                    Some(v) => w.options.insert(k.into(), v.clone()),
                    None => w.options.remove(k),
                };
            }
        });
    }

    fn title(&self, ui: &Ui, r: Rect, s: &str, ink: Ink) {
        ui.c.text(s, r, &Font::ui(12.5).weight(600), ink.soft(), Align::Left, VAlign::Middle);
    }

    /// One text line in its box. Returns (changed, enter, erased while empty, up, down).
    fn line(&mut self, ui: &mut Ui, r: Rect, key: &'static str, i: usize, hint: &str, ink: Ink) -> (bool, bool, bool, bool, bool) {
        let id = ui::id(("line", key, i));
        if self.focus == Some((key, i)) {
            ui.take_focus(id);
            self.focus = None;
        }
        let was_empty = self.lines[key][i].text.is_empty();
        ui.c.fill(r, 9.0, ink.fill());
        let f = &mut self.lines.get_mut(key).unwrap()[i];
        let e = ui.field(id, r.pad(11.0, 0.0), f, hint, &Font::ui(13.5), ink);
        let on = ui.on(ui::id((id, "on")), e.focused);
        ui.c.stroke(r, 9.0, 1.4, ink.accent.fade(on));
        let k = |ui: &Ui, k: u16| e.focused && ui.key(k);
        (e.changed, e.enter, was_empty && k(ui, VK_BACK.0), k(ui, VK_UP.0), k(ui, VK_DOWN.0))
    }

    fn colors(&mut self, ui: &mut Ui, r: Rect, name: &'static str, now: Option<Color>, auto: Color, ink: Ink) -> (Option<Option<Color>>, f32) {
        let mut out = None;
        let mut list: Vec<Option<Color>> = vec![None];
        if name == "ink" {
            list.extend([Some(Color::WHITE), Some(Color::hex(0x15161A))]);
        }
        list.extend(SWATCHES.iter().take(if name == "ink" { 6 } else { 8 }).map(|c| Some(Color::hex(*c))));
        let step = r.w / (list.len() + 1) as f32;
        for (i, c) in list.iter().enumerate() {
            let b = rect(r.x + i as f32 * step, r.y, step, 30.0);
            let (a, h, _) = ui.pressable(ui::id((name, i)), b);
            let k = 9.5 + 1.5 * h;
            let on = *c == now;
            match c {
                Some(c) => ui.c.circle(b.cx(), b.cy(), k, *c),
                None => {
                    // Its own colour, or the one the wallpaper asks for.
                    ui.c.circle(b.cx(), b.cy(), k, auto);
                    ui.c.text("A", b, &Font::ui(11.0).weight(700), auto.ink(), Align::Center, VAlign::Middle);
                }
            }
            ui.c.ring(b.cx(), b.cy(), k + if on { 3.0 } else { 0.0 }, if on { 2.0 } else { 1.0 }, if on { ink.accent } else { ink.text.fade(0.22) });
            if a.clicked {
                out = Some(*c);
            }
        }
        let b = rect(r.right() - step, r.y, step, 30.0);
        let (a, h, _) = ui.pressable(ui::id((name, "any")), b);
        let open = self.palette == Some(name);
        let own = now.filter(|n| !list.contains(&Some(*n)));
        for i in 0..24 {
            ui.c.arc(b.cx(), b.cy(), 8.0 + h, i as f32 * 15.0, 16.0, 4.5, Color::from_hsv(i as f32 / 24.0, 0.8, 1.0));
        }
        ui.c.circle(b.cx(), b.cy(), 5.5, own.unwrap_or(ink.text.fade(0.0)));
        if open || own.is_some() {
            ui.c.ring(b.cx(), b.cy(), 13.0, 2.0, ink.accent);
        }
        if a.clicked {
            self.palette = if open { None } else { Some(name) };
        }
        let mut used = 30.0;
        if open {
            if let Some(c) = ui.color_picker(ui::id((name, "picker")), rect(r.x, r.y + 40.0, r.w, 150.0), now.unwrap_or(auto)) {
                out = Some(Some(c));
            }
            used += 164.0;
        }
        (out, used)
    }

    fn slide(&mut self, ui: &mut Ui, r: Rect, name: &str, v: f32, text: String, ink: Ink) -> Option<f32> {
        self.title(ui, rect(r.x, r.y, 74.0, r.h), name, ink);
        ui.c.text(&text, rect(r.right() - 46.0, r.y, 46.0, r.h), &Font::ui(12.5), ink.soft(), Align::Right, VAlign::Middle);
        ui.slider(ui::id(("slide", name)), rect(r.x + 74.0, r.y, r.w - 126.0, r.h), v, ink)
    }

    fn calendar(&mut self, ui: &mut Ui, r: Rect, key: &str, ink: Ink) -> f32 {
        let (y, m) = self.month;
        let picked = parse_date(self.p.opt(key));
        ui.c.text(&format!("{} de {y}", velvet_art::Clock { month: m, ..world::clock() }.month_name()), rect(r.x, r.y, r.w, 28.0), &Font::ui(13.0).weight(600), ink.text, Align::Center, VAlign::Middle);
        for (i, (g, d)) in [("\u{E76B}", -1i32), ("\u{E76C}", 1)].into_iter().enumerate() {
            let b = rect(if i == 0 { r.x } else { r.right() - 28.0 }, r.y, 28.0, 28.0);
            if ui.icon_button(ui::id(("month", i)), b, g, 12.0, ink).clicked {
                let n = y * 12 + m as i32 - 1 + d;
                self.month = (n.div_euclid(12), n.rem_euclid(12) as u32 + 1);
            }
        }
        let w = r.w / 7.0;
        // 1 January 1970 was a Thursday.
        let first = (epoch_day(y, m, 1) + 3).rem_euclid(7) as u32;
        let c = world::clock();
        for d in 1..=month_days(y, m) {
            let i = first + d - 1;
            let b = rect(r.x + (i % 7) as f32 * w, r.y + 32.0 + (i / 7) as f32 * 29.0, w, 29.0);
            let (a, h, _) = ui.pressable(ui::id(("day", d)), b);
            let on = picked == Some((y, m, d));
            ui.c.circle(b.cx(), b.cy(), 13.0, if on { ink.accent } else { ink.text.fade(0.10 * h) });
            let today = (y, m, d) == (c.year, c.month, c.day);
            ui.c.text(&d.to_string(), b, &Font::ui(12.5).weight(if on || today { 700 } else { 450 }), if on { ink.accent.ink() } else if today { ink.accent } else { ink.text }, Align::Center, VAlign::Middle);
            if a.clicked {
                self.set(key, format!("{y}-{m:02}-{d:02}"));
            }
        }
        32.0 + ((first + month_days(y, m) - 1) / 7 + 1) as f32 * 29.0
    }

    /// The programs chosen, and a search to add more.
    fn programs(&mut self, ui: &mut Ui, r: Rect, key: &'static str, ink: Ink) -> f32 {
        let mut have: Vec<String> = self.p.opt(key).lines().map(|l| l.to_owned()).filter(|l| !l.is_empty()).collect();
        let mut y = r.y;
        let mut gone = None;
        let step = r.w / 8.0;
        for (i, p) in have.iter().take(8).enumerate() {
            let b = rect(r.x + i as f32 * step, y, step, 40.0);
            let (a, h, _) = ui.pressable(ui::id(("app", i)), b);
            if let Some(img) = apps::icon(p) {
                ui.c.image(&img, b.center(28.0, 28.0), 1.0 - 0.6 * h);
            }
            ui.c.icon("\u{E711}", b, 13.0, ink.text.fade(h));
            if a.clicked {
                gone = Some(i);
            }
        }
        if !have.is_empty() {
            y += 48.0;
        }
        if let Some(i) = gone {
            have.remove(i);
            self.set(key, have.join("\n"));
            return y - r.y;
        }
        let b = rect(r.x, y, r.w, 34.0);
        ui.c.fill(b, 9.0, ink.fill());
        ui.c.icon("\u{E721}", rect(b.x + 6.0, b.y, 26.0, b.h), 13.0, ink.soft());
        ui.field(ui::id("find"), rect(b.x + 36.0, b.y, b.w - 44.0, b.h), &mut self.search, "Añadir un programa", &Font::ui(13.5), ink);
        y += 40.0;
        let all = apps::all();
        let q = find::plain(&self.search.text);
        let mut list: Vec<_> = all.iter().filter(|a| !have.contains(&a.path())).map(|a| (if q.is_empty() { 0 } else { find::score(&find::plain(&a.name), &q) }, a)).filter(|x| x.0 > 0).collect();
        list.sort_by_key(|x| std::cmp::Reverse(x.0));
        let mut new = None;
        for (_, a) in list.into_iter().take(4) {
            let b = rect(r.x, y, r.w, 32.0);
            let (hit, h, _) = ui.pressable(ui::id(("found", &a.name)), b);
            ui.c.fill(b, 8.0, ink.text.fade(0.10 * h));
            if let Some(img) = apps::icon(&a.path()) {
                ui.c.image(&img, rect(b.x + 6.0, b.y + 5.0, 22.0, 22.0), 1.0);
            }
            ui.c.text(&a.name, rect(b.x + 38.0, b.y, b.w - 44.0, b.h), &Font::ui(13.0), ink.text, Align::Left, VAlign::Middle);
            if hit.clicked && have.len() < 8 {
                new = Some(a.path());
            }
            y += 32.0;
        }
        if let Some(n) = new {
            have.push(n);
            self.search.set("");
            self.set(key, have.join("\n"));
        }
        y - r.y
    }

    fn body(&mut self, ui: &mut Ui, r: Rect, skin_ink: Ink) -> f32 {
        let ink = skin_ink;
        let mut y = r.y;
        for o in self.d.opts {
            let row = rect(r.x, y, r.w, 26.0);
            match o.field {
                Field::Switch(default) => {
                    let on = match self.p.opt(o.key) {
                        "" => default,
                        v => v == "si",
                    };
                    let b = rect(r.x, y, r.w, 34.0);
                    ui.c.text(o.name, b, &Font::ui(13.5), ink.text, Align::Left, VAlign::Middle);
                    if ui.switch(ui::id(("switch", o.key)), b, on, ink) {
                        self.set(o.key, if on { "no" } else { "si" }.into());
                    }
                    y += 42.0;
                }
                Field::Choice(list) => {
                    self.title(ui, row, o.name, ink);
                    y += 28.0;
                    let now = self.p.opt(o.key).to_owned();
                    let now = list.iter().position(|l| *l == now).unwrap_or(0);
                    // As many per line as fit.
                    let (mut x, f) = (r.x, Font::ui(12.5));
                    for (i, l) in list.iter().enumerate() {
                        let w = ui.c.measure(l, &f, 1e3).0 + 24.0;
                        if x + w > r.right() + 1.0 {
                            x = r.x;
                            y += 34.0;
                        }
                        let (a, h, b) = ui.pressable(ui::id(("pick", o.key, i)), rect(x, y, w, 28.0));
                        let k = ui.on(ui::id(("picked", o.key, i)), i == now);
                        ui.c.fill(b, 14.0, ink.text.fade(0.08 + 0.05 * h).mix(ink.accent, k));
                        ui.c.text(l, b, &f, ink.text.mix(ink.accent.ink(), k), Align::Center, VAlign::Middle);
                        if a.clicked {
                            self.set(o.key, if i == 0 { String::new() } else { l.to_string() });
                        }
                        x += w + 6.0;
                    }
                    y += 40.0;
                }
                Field::Number(from, to, default) => {
                    let v = self.p.opt(o.key).parse().unwrap_or(default).clamp(from, to);
                    let k = (v - from) as f32 / (to - from) as f32;
                    self.title(ui, row, o.name, ink);
                    ui.c.text(&v.to_string(), row, &Font::ui(13.0).weight(600), ink.text, Align::Right, VAlign::Middle);
                    if let Some(k) = ui.slider(ui::id(("number", o.key)), rect(r.x, y + 26.0, r.w, 24.0), k, ink) {
                        let step = if to - from > 40 { 5 } else { 1 };
                        let n = from + ((k * (to - from) as f32) / step as f32).round() as i32 * step;
                        self.set(o.key, n.to_string());
                    }
                    y += 58.0;
                }
                Field::Text => {
                    self.title(ui, row, o.name, ink);
                    let (changed, ..) = self.line(ui, rect(r.x, y + 27.0, r.w, 34.0), o.key, 0, "", ink);
                    if changed {
                        let s = self.lines[o.key][0].text.clone();
                        self.set(o.key, s);
                    }
                    y += 70.0;
                }
                Field::Long => {
                    self.title(ui, row, o.name, ink);
                    y += 27.0;
                    let (mut add, mut del, mut any) = (None, None, false);
                    for i in 0..self.lines[o.key].len() {
                        let (changed, enter, erase, up, down) = self.line(ui, rect(r.x, y, r.w, 32.0), o.key, i, if i == 0 { "Escribe aquí" } else { "" }, ink);
                        any |= changed;
                        if enter {
                            add = Some(i + 1);
                        }
                        if erase && i > 0 {
                            del = Some(i);
                        }
                        if up && i > 0 {
                            self.focus = Some((o.key, i - 1));
                        }
                        if down && i + 1 < self.lines[o.key].len() {
                            self.focus = Some((o.key, i + 1));
                        }
                        y += 36.0;
                    }
                    let l = self.lines.get_mut(o.key).unwrap();
                    if let Some(i) = add.filter(|_| l.len() < 14) {
                        l.insert(i, TextField::default());
                        self.focus = Some((o.key, i));
                    }
                    if let Some(i) = del {
                        l.remove(i);
                        self.focus = Some((o.key, i - 1));
                        any = true;
                    }
                    if any {
                        let s = l.iter().map(|f| f.text.strip_prefix("✓ ").map_or(f.text.clone(), |s| format!("+{s}"))).collect::<Vec<_>>().join("\n").trim_end().to_owned();
                        self.set(o.key, s);
                    }
                    y += 8.0;
                }
                Field::Date => {
                    self.title(ui, row, o.name, ink);
                    y += 26.0 + self.calendar(ui, rect(r.x, y + 26.0, r.w, 0.0), o.key, ink) + 8.0;
                }
                Field::Photos(max) => {
                    let n = self.p.opt(o.key).lines().count();
                    let text = if n == 0 { if max > 1 { "Elegir fotos" } else { "Elegir una foto" } } else { "Cambiar" };
                    let w = if n > 0 { (r.w - 8.0) / 2.0 } else { r.w };
                    if ui.button(ui::id("photos"), rect(r.x, y, w, 34.0), text, "\u{E91B}", Kind::Plain, ink) {
                        let (uid, key) = (self.uid, o.key);
                        files::pick(What::Pictures, max > 1, move |v| {
                            let s = v.iter().take(max).map(|p| p.to_string_lossy()).collect::<Vec<_>>().join("\n");
                            widgets::change(uid, |p| {
                                p.options.insert(key.into(), s);
                            });
                        });
                    }
                    if n > 0 && ui.button(ui::id("no photos"), rect(r.x + w + 8.0, y, w, 34.0), "Quitar", "", Kind::Ghost, ink) {
                        self.set(o.key, String::new());
                    }
                    y += 46.0;
                }
                Field::Apps => {
                    y += self.programs(ui, rect(r.x, y, r.w, 0.0), o.key, ink) + 10.0;
                }
            }
        }
        self.title(ui, rect(r.x, y, r.w, 24.0), "Color de acento", ink);
        let now = Color::parse(self.p.opt("accent"));
        let (c, used) = self.colors(ui, rect(r.x, y + 26.0, r.w, 0.0), "accent", now, Color::hex(self.d.accent), ink);
        if let Some(c) = c {
            self.set("accent", c.map_or(String::new(), |c| c.to_hex()));
        }
        y += used + 34.0;
        self.title(ui, rect(r.x, y, r.w, 24.0), "Letras y líneas", ink);
        let (c, used) = self.colors(ui, rect(r.x, y + 26.0, r.w, 0.0), "ink", Color::parse(&self.p.color), Color::hex(0x9AA0AA), ink);
        if let Some(c) = c {
            self.p.color = c.map_or(String::new(), |c| c.to_hex());
            self.apply();
        }
        y += used + 36.0;
        let (lo, hi) = (SCALE.0.ln(), SCALE.1.ln());
        let k = (self.p.scale.ln() - lo) / (hi - lo);
        if let Some(k) = self.slide(ui, rect(r.x, y, r.w, 28.0), "Tamaño", k, format!("{:.0} %", self.p.scale * 100.0), ink) {
            self.p.scale = (lo + k * (hi - lo)).exp();
            self.apply();
        }
        y += 32.0;
        if let Some(k) = self.slide(ui, rect(r.x, y, r.w, 28.0), "Opacidad", (self.p.opacity - 0.1) / 0.9, format!("{:.0} %", self.p.opacity * 100.0), ink) {
            self.p.opacity = 0.1 + 0.9 * k;
            self.apply();
        }
        y += 32.0;
        if let Some(k) = self.slide(ui, rect(r.x, y, r.w, 28.0), "Giro", (self.p.rotation + 180.0) / 360.0, format!("{:.0}°", self.p.rotation), ink) {
            let a = k * 360.0 - 180.0;
            // Straight is easy to find again.
            self.p.rotation = if a.abs() < 5.0 { 0.0 } else { a.round() };
            self.apply();
        }
        y += 36.0;
        if self.d.shadow {
            let on = self.p.opt("shadow") != "no";
            let b = rect(r.x, y, r.w, 34.0);
            ui.c.text("Sombra suave", b, &Font::ui(13.5), ink.text, Align::Left, VAlign::Middle);
            if ui.switch(ui::id("shadow"), b, on, ink) {
                self.set("shadow", if on { "no".into() } else { String::new() });
            }
            y += 40.0;
        }
        let b = rect(r.x, y, r.w, 34.0);
        ui.c.text("Fijo en su sitio", b, &Font::ui(13.5), ink.text, Align::Left, VAlign::Middle);
        if ui.switch(ui::id("locked"), b, self.p.locked, ink) {
            self.p.locked = !self.p.locked;
            self.apply();
        }
        y + 38.0 - r.y
    }
}

const HEAD: f32 = 54.0;

impl Panel for Editor {
    fn size(&mut self, _: &mut Ui) -> (f32, f32) {
        (W, (self.tall + HEAD + 16.0).min(TALLEST))
    }

    fn paint(&mut self, ui: &mut Ui, r: Rect, skin: &Skin) {
        // The corner handle and the wheel also change it while this is open.
        if let Some(w) = widgets::get(self.uid)
            && ui.mouse.is_none()
        {
            (self.p.scale, self.p.rotation, self.p.locked) = (w.scale, w.rotation, w.locked);
        }
        let ink = skin.ink(&mut ui.c, r, 18.0);
        let head = rect(r.x + 18.0, r.y, r.w - 30.0, HEAD);
        ui.c.text(self.d.name, head, &Font::new("Segoe UI Variable Display", 19.0, 650), ink.text, Align::Left, VAlign::Middle);
        if ui.icon_button(ui::id("remove"), rect(head.right() - 30.0, head.cy() - 15.0, 30.0, 30.0), "\u{E74D}", 14.0, ink).clicked {
            let uid = self.uid;
            window::timer(0, false, move || widgets::remove(uid));
        }
        let view = rect(r.x, r.y + HEAD, r.w, r.h - HEAD - 8.0);
        let id = ui::id("editor");
        let off = ui.scrolled(id, &self.scroll);
        ui.clip(view);
        let tall = self.body(ui, rect(r.x + 18.0, view.y - off, r.w - 36.0, view.h), ink);
        ui.unclip();
        let mut s = self.scroll;
        ui.scroll(id, view, tall, &mut s, ink);
        self.scroll = s;
        if (tall - self.tall).abs() > 0.5 {
            self.tall = tall;
            ui.animate();
        }
    }
}
