//! The start menu: fifteen designs over the same search, pinned programs, recent files and the whole list.
use crate::apps::{self, App};
use crate::bar::letter;
use crate::find::{self, Hit, What};
use crate::popup::{self, Entry, Panel, Place};
use crate::skin::Skin;
use crate::sys::user;
use crate::world;
use std::rc::Rc;
use velvet_core::mods::Mod;
use velvet_gfx::controls::{Ink, Scroll, TextField};
use velvet_gfx::{Align, Color, Font, GlassStyle, Rect, Ui, VAlign, rect, ui, window};
use windows::Win32::UI::Input::KeyboardAndMouse::*;

mod looks;

const PINS: &str = "startmenu_pins.json";
const FIRST: &[&str] = &[
    "Microsoft Edge", "Google Chrome", "Brave", "Firefox", "Explorador de archivos", "File Explorer", "Configuración", "Settings", "Microsoft Store",
    "Bloc de notas", "Notepad", "Calculadora", "Calculator", "Fotos", "Photos", "Terminal", "Spotify", "Discord", "Visual Studio Code", "Steam", "Word",
    "Excel", "PowerPoint", "Outlook", "Paint",
];

pub fn pins() -> Vec<String> {
    if velvet_core::data_dir().join(PINS).exists() {
        return velvet_core::load(PINS);
    }
    let all = apps::all();
    FIRST.iter().filter_map(|n| all.iter().find(|a| a.name.eq_ignore_ascii_case(n)).map(|a| a.id.clone())).collect()
}

pub fn set_pins(v: &[String]) {
    let _ = velvet_core::save(PINS, &v);
}

fn toggle_pin(id: &str) {
    let mut v = pins();
    if v.iter().any(|p| p.eq_ignore_ascii_case(id)) { v.retain(|p| !p.eq_ignore_ascii_case(id)) } else { v.push(id.into()) }
    set_pins(&v);
}

/// How the pieces are laid out.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Design {
    Glass,
    Sheet,
    Side,
    Search,
    Column,
    Mosaic,
    Pieces,
    Honey,
    Blocks,
    Paper,
    Round,
    Retro,
    Terminal,
    Words,
    Strip,
}

/// A design with what it is made of.
pub struct Theme {
    pub name: &'static str,
    pub design: Design,
    /// None is glass.
    paper: Option<u32>,
    /// None is Windows' accent.
    accent: Option<u32>,
    radius: f32,
    font: &'static str,
}

const fn theme(name: &'static str, design: Design, paper: Option<u32>, accent: Option<u32>, radius: f32, font: &'static str) -> Theme {
    Theme { name, design, paper, accent, radius, font }
}

const UI: &str = velvet_gfx::canvas::UI_FONT;

pub const THEMES: &[Theme] = &[
    theme("Cristal", Design::Glass, None, None, 24.0, UI),
    theme("Liquid Glass", Design::Pieces, None, None, 34.0, UI),
    theme("Panal", Design::Honey, None, None, 30.0, UI),
    theme("Mosaico", Design::Mosaic, None, None, 24.0, UI),
    theme("Bloques", Design::Blocks, Some(0x141518), Some(0xF2A33A), 10.0, UI),
    theme("Papel", Design::Paper, Some(0xF3EBDC), Some(0xA8432B), 6.0, "Georgia"),
    theme("Radial", Design::Round, Some(0x0E2C33), Some(0x6FD6C4), 300.0, UI),
    theme("Retro", Design::Retro, Some(0xC6C8CB), Some(0x16336E), 0.0, "Tahoma"),
    theme("Terminal", Design::Terminal, Some(0x0B110D), Some(0x7BE38B), 9.0, "Cascadia Mono"),
    theme("Tinta", Design::Words, Some(0xFFFFFF), Some(0x111111), 2.0, UI),
    theme("Franja", Design::Strip, Some(0x17365F), Some(0xFFC857), 26.0, UI),
    theme("Una hoja", Design::Sheet, Some(0xE6EEE2), Some(0x2C7A4B), 32.0, UI),
    theme("Lado a lado", Design::Side, Some(0x3A1D1A), Some(0xFF9A6B), 18.0, UI),
    theme("Columna", Design::Column, Some(0xF4C34F), Some(0x8A3B12), 22.0, UI),
    theme("Solo búsqueda", Design::Search, None, None, 24.0, UI),
];

impl Theme {
    pub fn of(name: &str) -> &'static Theme {
        THEMES.iter().find(|t| t.name == name).unwrap_or(&THEMES[0])
    }
}

/// What the chosen design is made of, with the colour and the opacity of the person.
pub fn skin_of(m: &Mod) -> Skin {
    let (t, own, v) = (Theme::of(m.theme()), Color::parse(&m.bar_color), m.glass_blur as f32 / 100.0);
    match (t.paper, t.design) {
        (Some(p), _) => Skin::plain(own.unwrap_or(Color::hex(p)), v),
        // Loose pieces are a thick lens: what is behind bends at their edges.
        (_, Design::Pieces | Design::Honey) => Skin::Glass(
            GlassStyle { refraction: 1.0, dispersion: 0.42, specular: 0.62, rim: 0.30, splay: 0.32, ..GlassStyle::REGULAR }.sized(170.0).solid(v).dye(own, v),
        ),
        _ => Skin::of_panel(m),
    }
}

pub struct Start {
    theme: &'static Theme,
    zoom: f32,
    pub query: TextField,
    apps: Rc<Vec<App>>,
    pinned: Vec<App>,
    pub recent: Vec<(Hit, String)>,
    results: Vec<Hit>,
    big: bool,
    show_user: bool,
    all: bool,
    power: bool,
    scroll: Scroll,
    scroll2: Scroll,
    /// Everything that can be opened in this frame and the last, for the arrow keys.
    spots: Vec<(Rect, Hit)>,
    last: Vec<(Rect, Hit)>,
    at: Option<usize>,
    by_keys: bool,
    first: bool,
}

const TEXT: Font = Font::ui(13.0);

impl Start {
    pub fn new(m: &Mod) -> Start {
        let on = |p: &str| !m.disabled_parts.iter().any(|x| x == p);
        find::refresh_files();
        let mut s = Start {
            theme: Theme::of(m.theme()),
            zoom: if m.panel_size > 0 { m.panel_size as f32 / 100.0 } else { 1.0 },
            query: TextField::default(),
            apps: apps::all(),
            pinned: vec![],
            recent: if on("recent") { find::recent(6) } else { vec![] },
            results: vec![],
            big: on("big"),
            show_user: on("user"),
            all: false,
            power: false,
            scroll: Scroll::default(),
            scroll2: Scroll::default(),
            spots: vec![],
            last: vec![],
            at: None,
            by_keys: false,
            first: true,
        };
        s.read_pins();
        s
    }

    /// For the reviewing pictures.
    pub fn show_all(&mut self) {
        self.all = true;
    }

    pub fn search_now(&mut self) {
        self.results = find::search(&self.query.text, 30);
        self.at = (!self.results.is_empty()).then_some(0);
        self.by_keys = true;
        self.scroll.to = 0.0;
    }

    fn read_pins(&mut self) {
        self.pinned = pins().iter().filter_map(|id| self.apps.iter().find(|a| a.id.eq_ignore_ascii_case(id)).cloned()).collect();
    }

    fn go(&self, h: &Hit) {
        let h = h.clone();
        window::timer(0, false, move || {
            popup::close_all();
            h.run();
        });
    }

    /// One thing that opens. `r` is its whole box.
    fn spot(&mut self, ui: &mut Ui, r: Rect, hit: &Hit, ink: Ink, radius: f32) -> (f32, Rect) {
        let n = self.spots.len();
        let (a, h, b) = ui.pressable(ui::id(("spot", n)), r);
        ui.hand = false;
        self.spots.push((r, hit.clone()));
        if a.hover {
            // The pointer takes over from the keys only when it moves.
            if !self.by_keys {
                self.at = None;
            }
        }
        let on = self.at == Some(n);
        let k = h.max(on as u8 as f32);
        match self.theme.design {
            Design::Retro => ui.c.fill(b, 0.0, ink.accent.fade(k)),
            Design::Terminal => ui.c.fill(b, 0.0, ink.accent.fade(0.20 * k)),
            Design::Words => {}
            _ => ui.c.fill(b, radius.min(self.theme.radius), ink.text.fade(0.10 * k)),
        }
        if a.clicked {
            self.go(hit);
        }
        if a.right {
            self.menu(ui, hit);
        }
        (k, b)
    }

    fn menu(&self, ui: &Ui, hit: &Hit) {
        let Some(win) = popup::window_of("start") else { return };
        let (x, y) = ui.mouse.unwrap_or_default();
        let (o, s) = (win.rect(), win.scale());
        let place = Place { anchor: rect(o.x + x * s, o.y + y * s, 1.0, 1.0), edge: 1, gap: 4.0 };
        let mut v = vec![];
        let h = hit.clone();
        v.push(Entry::item("\u{E8A7}", "Abrir", move || {
            popup::close_all();
            h.run();
        }));
        match &hit.what {
            What::App(a) => {
                let on = pins().iter().any(|p| p.eq_ignore_ascii_case(&a.id));
                let id = a.id.clone();
                v.push(Entry::item(if on { "\u{E77A}" } else { "\u{E718}" }, if on { "Quitar de Inicio" } else { "Fijar en Inicio" }, move || {
                    toggle_pin(&id);
                    world::notify(world::Topic::Windows);
                }));
                let app = a.clone();
                v.push(Entry::item("\u{E840}", "Fijar en la barra", move || crate::tasks::pin_app(&app)));
                if a.target.to_lowercase().ends_with(".exe") {
                    let t = a.target.clone();
                    v.push(Entry::item("\u{E7EF}", "Ejecutar como administrador", move || {
                        popup::close_all();
                        crate::run_as_admin(&t);
                    }));
                    let t = a.target.clone();
                    v.push(Entry::item("\u{E838}", "Abrir la carpeta", move || {
                        popup::close_all();
                        crate::run("explorer.exe", &format!("/select,\"{t}\""));
                    }));
                }
            }
            What::File(p) => {
                let p = if p.extension().is_some_and(|e| e == "lnk") { crate::tasks::shortcut_target(p).map(Into::into).unwrap_or(p.clone()) } else { p.clone() };
                v.push(Entry::item("\u{E838}", "Abrir la carpeta", move || {
                    popup::close_all();
                    crate::run("explorer.exe", &format!("/select,\"{}\"", p.display()));
                }));
            }
            What::Setting(_) => {}
        }
        window::timer(0, false, move || {
            let v = v.iter().map(|e| e.copy()).collect();
            popup::submenu("start", place, Skin::glass(0.8, None), v);
        });
    }

    fn picture(&self, ui: &Ui, r: Rect, hit: &Hit, ink: Ink) {
        match &hit.what {
            What::Setting(_) => {
                ui.c.fill(r, r.w * 0.26, ink.fill());
                ui.c.icon("\u{E713}", r, r.w * 0.52, ink.text);
            }
            _ => match apps::icon(&hit.icon()) {
                Some(i) => ui.c.image(&i, r.fit(i.w, i.h), 1.0),
                None => letter(ui, r, &hit.name, ink.text),
            },
        }
    }

    /// The letter of the design.
    fn font(&self, size: f32) -> Font {
        Font { family: self.theme.font, ..Font::ui(size) }
    }

    /// Icon with its name below.
    fn tile(&mut self, ui: &mut Ui, r: Rect, hit: &Hit, size: f32, ink: Ink) {
        let (k, b) = self.spot(ui, r, hit, ink, 14.0);
        let i = rect(b.cx() - size / 2.0, b.y + (b.h - size - 24.0) / 2.0, size, size);
        let g = 1.0 + 0.04 * k;
        self.picture(ui, i.center(size * g, size * g), hit, ink);
        ui.c.text(&hit.name, rect(b.x + 4.0, i.bottom() + 6.0, b.w - 8.0, 18.0), &self.font(12.0), ink.text.fade(0.92), Align::Center, VAlign::Middle);
    }

    fn row(&mut self, ui: &mut Ui, r: Rect, hit: &Hit, detail: &str, ink: Ink) {
        let (k, b) = self.spot(ui, r, hit, ink, 11.0);
        // On a full bar the text turns.
        let ink = if self.theme.design == Design::Retro { Ink { text: ink.text.mix(Color::WHITE, k), ..ink } } else { ink };
        let s = (b.h - 16.0).min(32.0);
        self.picture(ui, rect(b.x + 10.0, b.cy() - s / 2.0, s, s), hit, ink);
        let x = b.x + s + 22.0;
        let w = b.right() - x - 10.0;
        if detail.is_empty() {
            ui.c.text(&hit.name, rect(x, b.y, w, b.h), &self.font(13.0), ink.text, Align::Left, VAlign::Middle);
        } else {
            ui.c.text(&hit.name, rect(x, b.cy() - 17.0, w, 17.0), &self.font(13.0), ink.text, Align::Left, VAlign::Middle);
            ui.c.text(detail, rect(x, b.cy() + 0.5, w, 16.0), &self.font(11.5), ink.soft(), Align::Left, VAlign::Middle);
        }
    }

    fn heading(&self, ui: &Ui, r: Rect, text: &str, ink: Ink) {
        ui.c.text(text, r, &self.font(12.5).weight(600), ink.text.fade(0.8), Align::Left, VAlign::Middle);
    }

    fn search_box(&mut self, ui: &mut Ui, r: Rect, ink: Ink, size: f32) {
        ui.c.fill(r, (r.h / 2.0).min(self.theme.radius), ink.text.fade(if ink.on_dark() { 0.10 } else { 0.065 }));
        ui.c.icon("\u{E721}", rect(r.x + 4.0, r.y, r.h, r.h), size + 1.5, ink.soft());
        self.query_field(ui, rect(r.x + r.h + 4.0, r.y, r.w - r.h - 20.0, r.h), "Busca apps, archivos y ajustes", self.font(size), ink);
    }

    fn query_field(&mut self, ui: &mut Ui, r: Rect, hint: &str, font: Font, ink: Ink) {
        let id = ui::id("query");
        ui.take_focus(id);
        let e = ui.field(id, r, &mut self.query, hint, &font, ink);
        if e.changed {
            self.search_now();
        }
        if e.enter
            && let Some((_, h)) = self.at.or((!self.query.text.is_empty()).then_some(0)).and_then(|i| self.last.get(i)).cloned()
        {
            self.go(&h);
        }
    }

    fn searching(&self) -> bool {
        !self.query.text.trim().is_empty()
    }

    /// What was found, the best one first and larger.
    fn found(&mut self, ui: &mut Ui, r: Rect, ink: Ink) {
        if self.results.is_empty() {
            let c = rect(r.x, r.y + r.h * 0.34, r.w, 24.0);
            ui.c.icon("\u{E721}", c.shift(0.0, -36.0), 28.0, ink.faint());
            ui.c.text("Nada con ese nombre", c, &Font::ui(14.0).weight(600), ink.text, Align::Center, VAlign::Middle);
            ui.c.text("Prueba con otra palabra", c.shift(0.0, 22.0), &TEXT, ink.soft(), Align::Center, VAlign::Middle);
            return;
        }
        let y0 = ui.scrolled(ui::id("found"), &self.scroll);
        let hits = self.results.clone();
        let content = 60.0 + (hits.len() - 1) as f32 * 48.0 + 4.0;
        ui.clip(r);
        let mut y = r.y - y0;
        for (i, h) in hits.iter().enumerate() {
            let hh = if i == 0 { 60.0 } else { 48.0 };
            self.row(ui, rect(r.x, y, r.w - 8.0, hh), h, &h.detail, ink);
            y += hh;
        }
        ui.unclip();
        self.follow(r, content);
        ui.scroll(ui::id("found"), r, content, &mut self.scroll, ink);
    }

    /// Scrolls to what the arrows chose.
    fn follow(&mut self, view: Rect, _content: f32) {
        if self.by_keys
            && let Some((b, _)) = self.at.and_then(|i| self.spots.get(i))
        {
            if b.y < view.y {
                self.scroll.to -= view.y - b.y;
            } else if b.bottom() > view.bottom() {
                self.scroll.to += b.bottom() - view.bottom();
            }
        }
    }

    fn grid(&mut self, ui: &mut Ui, r: Rect, list: &[App], cols: usize, cell: f32, size: f32, ink: Ink) -> f32 {
        let w = r.w / cols as f32;
        for (i, a) in list.iter().enumerate() {
            let b = rect(r.x + (i % cols) as f32 * w, r.y + (i / cols) as f32 * cell, w, cell);
            self.tile(ui, b.inset(2.0), &Hit::app(a), size, ink);
        }
        list.len().div_ceil(cols) as f32 * cell
    }

    /// Every program under its letter.
    fn whole_list(&mut self, ui: &mut Ui, r: Rect, ink: Ink, second: bool) {
        let id = ui::id("all");
        let mut s = if second { self.scroll2 } else { self.scroll };
        let y0 = ui.scrolled(id, &s);
        ui.clip(r);
        let mut y = r.y - y0;
        let mut letter = ' ';
        for a in self.apps.clone().iter() {
            let l = find::plain(&a.name).chars().next().unwrap_or('#');
            let l = if l.is_alphabetic() { l.to_ascii_uppercase() } else { '#' };
            if l != letter {
                letter = l;
                if y > r.y - 40.0 && y < r.bottom() {
                    self.heading(ui, rect(r.x + 10.0, y + 4.0, 60.0, 26.0), &l.to_string(), ink);
                }
                y += 32.0;
            }
            // Only what is in sight.
            if y > r.y - 44.0 && y < r.bottom() {
                self.row(ui, rect(r.x, y, r.w - 10.0, 42.0), &Hit::app(a), "", ink);
            }
            y += 42.0;
        }
        ui.unclip();
        ui.scroll(id, r, y + y0 - r.y, &mut s, ink);
        if second { self.scroll2 = s } else { self.scroll = s }
    }

    fn recents(&mut self, ui: &mut Ui, r: Rect, cols: usize, ink: Ink) {
        let w = r.w / cols as f32;
        let rows = (r.h / 48.0) as usize;
        for (i, (h, when)) in self.recent.clone().iter().take(rows * cols).enumerate() {
            let b = rect(r.x + (i % cols) as f32 * w, r.y + (i / cols) as f32 * 48.0, w, 48.0);
            self.row(ui, b, h, when, ink);
        }
    }

    /// Account on one side, settings and power on the other. The power choices open in the same line.
    fn footer(&mut self, ui: &mut Ui, r: Rect, ink: Ink) {
        let open = ui.spring(ui::id("power"), self.power as u8 as f32, 0.3, 0.9).clamp(0.0, 1.0);
        let b = rect(r.right() - 38.0, r.cy() - 19.0, 38.0, 38.0);
        if ui.icon_button(ui::id("off"), b, if self.power { "\u{E711}" } else { "\u{E7E8}" }, 16.0, ink).clicked {
            self.power = !self.power;
        }
        if open > 0.02 {
            let choices = user::POWER;
            let cw = ((r.w - 48.0) / 5.0).min(104.0);
            for (i, (p, g, name)) in choices.iter().enumerate() {
                let t = ((open * 1.6 - (4 - i) as f32 * 0.12).clamp(0.0, 1.0)).powf(0.8);
                let c = rect(b.x - 8.0 - (5 - i) as f32 * cw + (1.0 - t) * 26.0, r.y, cw, r.h);
                ui.c.layer(None, t);
                let (a, h, q) = ui.pressable(ui::id(("p", i)), c.inset(2.0));
                ui.c.fill(q, 12.0, if *p == user::Power::Off { Color::hex(0xE5484D).fade(0.85 * h) } else { ink.text.fade(0.10 * h) });
                let small = cw < 84.0;
                if small {
                    ui.c.icon(g, q, 16.0, ink.text);
                } else {
                    let f = Font::ui(11.5);
                    ui.c.icon(g, rect(q.x, q.cy() - 15.0, q.w, 16.0), 14.5, ink.text);
                    ui.c.text(name, rect(q.x, q.cy() + 2.0, q.w, 15.0), &f, ink.text, Align::Center, VAlign::Middle);
                }
                ui.c.unlayer();
                if a.clicked && self.power {
                    let p = *p;
                    window::timer(0, false, move || {
                        popup::close_all();
                        user::power(p);
                    });
                }
            }
        }
        if open < 0.98 {
            ui.c.layer(None, 1.0 - open);
            let g = b.shift(-42.0, 0.0);
            if ui.icon_button(ui::id("cfg"), g, "\u{E713}", 16.0, ink).clicked && !self.power {
                self.go(&Hit { what: What::Setting("ms-settings:"), name: String::new(), detail: String::new() });
            }
            if self.show_user {
                let name = user::name();
                let w = (ui.c.measure(name, &TEXT.weight(560), 260.0).0 + 58.0).min(r.w - 100.0);
                let (a, h, q) = ui.pressable(ui::id("me"), rect(r.x, r.y + 2.0, w, r.h - 4.0));
                ui.c.fill(q, q.h / 2.0, ink.text.fade(0.09 * h));
                let f = rect(q.x + 6.0, q.cy() - 15.0, 30.0, 30.0);
                match user::picture().and_then(|p| apps::thumbnail(p, 96)) {
                    Some(i) => ui.c.cover(&i, f, 15.0, 1.0),
                    None => {
                        ui.c.fill(f, 15.0, ink.accent);
                        let l: String = name.chars().take(1).collect();
                        ui.c.text(&l.to_uppercase(), f, &TEXT.weight(650), ink.accent.ink(), Align::Center, VAlign::Middle);
                    }
                }
                ui.c.text(name, rect(f.right() + 10.0, q.y, q.right() - f.right() - 14.0, q.h), &TEXT.weight(560), ink.text, Align::Left, VAlign::Middle);
                if a.clicked && !self.power {
                    self.go(&Hit::file(std::env::var("USERPROFILE").unwrap_or_default().into()));
                }
            }
            ui.c.unlayer();
        }
    }

    /// Heading with a small button at the right. True when pressed.
    fn heading_with(&self, ui: &mut Ui, r: Rect, text: &str, button: &str, ink: Ink) -> bool {
        self.heading(ui, r, text, ink);
        let w = ui.button_width(button, "") - 4.0;
        ui.button(ui::id(("go", text)), rect(r.right() - w, r.cy() - 13.0, w, 26.0), button, "", velvet_gfx::controls::Kind::Plain, ink)
    }

    fn arrows(&mut self, ui: &Ui) {
        let dir = [(VK_LEFT, -1.0, 0.0), (VK_RIGHT, 1.0, 0.0), (VK_UP, 0.0, -1.0), (VK_DOWN, 0.0, 1.0)].into_iter().find(|k| ui.key(k.0.0));
        let Some((_, dx, dy)) = dir else { return };
        if dx != 0.0 && self.searching() {
            return; // they move the caret
        }
        self.by_keys = true;
        let Some((from, _)) = self.at.and_then(|i| self.last.get(i)) else {
            self.at = (!self.last.is_empty()).then_some(0);
            return;
        };
        // The nearest one that way, preferring those in line.
        let far = |r: &Rect| {
            let (x, y) = (r.cx() - from.cx(), r.cy() - from.cy());
            let (along, off) = if dx != 0.0 { (x * dx, y.abs()) } else { (y * dy, x.abs()) };
            (along > 2.0).then_some(along + off * 2.5)
        };
        let best = self.last.iter().enumerate().filter_map(|(i, (r, _))| Some((i, far(r)?))).min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, _)) = best {
            self.at = Some(i);
        }
    }
}

impl Panel for Start {
    fn size(&mut self, ui: &mut Ui) -> (f32, f32) {
        let k = if self.big { 1.0 } else { 0.88 };
        let (w, h) = match self.theme.design {
            Design::Glass => {
                // As tall as what it holds, without holes.
                let rows = self.pinned.len().div_ceil(6).clamp(2, 4) as f32;
                let low = if self.recent.is_empty() { 0.0 } else { 34.0 + 48.0 * self.recent.len().div_ceil(2) as f32 };
                let more = if self.all || self.searching() { 60.0 } else { 0.0 };
                let h = ui.spring(ui::id("tall"), 174.0 + rows * 92.0 + low + more, 0.3, 1.0).round();
                return (if self.big { 620.0 } else { 560.0 }, h);
            }
            Design::Sheet => (620.0, 650.0),
            Design::Side => (840.0, 600.0),
            Design::Column => (350.0, 660.0),
            Design::Mosaic => (780.0, 570.0),
            Design::Pieces | Design::Honey | Design::Blocks | Design::Paper | Design::Round | Design::Retro | Design::Terminal | Design::Words | Design::Strip => return self.look_size(ui),
            Design::Search => {
                let h = if self.searching() { 88.0 + (self.results.len().clamp(3, 7) as f32) * 48.0 + 24.0 } else { 196.0 };
                return (600.0, ui.spring(ui::id("tall"), h, 0.28, 1.0).round());
            }
        };
        (w * if self.theme.design == Design::Column { 1.0 } else { k }, h * k)
    }

    fn zoom(&self) -> f32 {
        self.zoom
    }

    fn paint(&mut self, ui: &mut Ui, r: Rect, skin: &Skin) {
        if std::mem::take(&mut self.first) {
            self.at = None;
        }
        // Programs may have arrived, or a pin changed from its menu.
        self.apps = apps::all();
        self.read_pins();
        self.last = std::mem::take(&mut self.spots);
        self.arrows(ui);
        if self.by_keys && ui.mouse != Some(ui.press) && ui.keys.is_empty() && ui.typed.is_empty() && ui.holding() {
            self.by_keys = false;
        }
        let t = self.theme;
        let mine = |i: Ink| t.accent.map_or(i, |a| Ink::new(i.text, Color::hex(a)));
        if matches!(t.design, Design::Pieces | Design::Honey) {
            return self.loose(ui, r, skin);
        }
        let ink = mine(skin.ink(&mut ui.c, r, t.radius));
        let mut b = r.inset(18.0);
        match t.design {
            Design::Glass => self.glass(ui, &mut b, ink),
            Design::Sheet => self.sheet(ui, &mut b, ink),
            Design::Side => self.side(ui, &mut b, ink),
            Design::Column => self.column(ui, &mut b, ink),
            Design::Mosaic => self.mosaic(ui, &mut b, ink),
            Design::Pieces | Design::Honey => {}
            Design::Blocks | Design::Paper | Design::Round | Design::Retro | Design::Terminal | Design::Words | Design::Strip => self.look(ui, r, ink),
            Design::Search => {
                let s = b.cut_top(52.0);
                self.search_box(ui, s, ink, 17.0);
                b.cut_top(12.0);
                if self.searching() {
                    self.found(ui, b, ink);
                } else {
                    let v: Vec<App> = self.pinned.iter().take(6).cloned().collect();
                    self.grid(ui, b, &v, 6, 92.0, 38.0, ink);
                }
            }
        }
        if self.at.is_some_and(|i| i >= self.spots.len()) {
            self.at = None;
        }
    }
}

#[test]
fn every_start_menu_of_the_catalogue_exists() {
    let names: Vec<&str> = THEMES.iter().map(|t| t.name).collect();
    assert!(velvet_core::mods::START_THEMES.iter().all(|t| names.contains(t)) && names.len() == velvet_core::mods::START_THEMES.len());
    // No two are laid out the same.
    for (i, a) in THEMES.iter().enumerate() {
        assert!(THEMES[i + 1..].iter().all(|b| a.design != b.design), "{}", a.name);
    }
}

impl Start {
    fn glass(&mut self, ui: &mut Ui, b: &mut Rect, ink: Ink) {
        let s = b.cut_top(42.0);
        self.search_box(ui, s, ink, 14.0);
        let foot = b.cut_bottom(46.0);
        self.footer(ui, foot, ink);
        b.cut_top(10.0);
        b.cut_bottom(6.0);
        if self.searching() {
            return self.found(ui, *b, ink);
        }
        if self.all {
            let h = b.cut_top(34.0);
            if self.heading_with(ui, h, "Todas las apps", "Volver", ink) {
                self.all = false;
                self.scroll.to = 0.0;
            }
            return self.whole_list(ui, *b, ink, false);
        }
        let h = b.cut_top(34.0);
        if self.heading_with(ui, h, "Fijadas", "Todas", ink) {
            self.all = true;
            self.scroll.to = 0.0;
        }
        let low = if self.recent.is_empty() { 0.0 } else { 34.0 + 48.0 * self.recent.len().div_ceil(2) as f32 };
        let recents = b.cut_bottom(low);
        let v: Vec<App> = self.pinned.iter().take(6 * (b.h / 92.0) as usize).cloned().collect();
        if v.is_empty() {
            ui.c.text("Fija aquí tus apps: clic derecho sobre cualquiera, en Todas.", *b, &TEXT, ink.soft(), Align::Center, VAlign::Middle);
        }
        self.grid(ui, *b, &v, 6, 92.0, 38.0, ink);
        if low > 0.0 {
            let mut q = recents;
            let h = q.cut_top(34.0);
            self.heading(ui, h, "Lo último que abriste", ink);
            self.recents(ui, q, 2, ink);
        }
    }

    /// One sheet: pinned first and every program after, all in the same scroll.
    fn sheet(&mut self, ui: &mut Ui, b: &mut Rect, ink: Ink) {
        let s = b.cut_top(42.0);
        self.search_box(ui, s, ink, 14.0);
        let foot = b.cut_bottom(46.0);
        self.footer(ui, foot, ink);
        b.cut_top(8.0);
        b.cut_bottom(6.0);
        if self.searching() {
            return self.found(ui, *b, ink);
        }
        let id = ui::id("sheet");
        let y0 = ui.scrolled(id, &self.scroll);
        ui.clip(*b);
        let mut y = b.y - y0;
        self.heading(ui, rect(b.x + 6.0, y, 200.0, 34.0), "Fijadas", ink);
        y += 34.0;
        let v = self.pinned.clone();
        y += self.grid(ui, rect(b.x, y, b.w - 8.0, 0.0), &v, 6, 92.0, 38.0, ink) + 12.0;
        self.heading(ui, rect(b.x + 6.0, y, 200.0, 34.0), "Todas", ink);
        y += 34.0;
        let apps = self.apps.clone();
        let w = (b.w - 8.0) / 3.0;
        for (i, a) in apps.iter().enumerate() {
            let q = rect(b.x + (i % 3) as f32 * w, y + (i / 3) as f32 * 42.0, w, 42.0);
            if q.bottom() > b.y && q.y < b.bottom() {
                self.row(ui, q, &Hit::app(a), "", ink);
            }
        }
        y += apps.len().div_ceil(3) as f32 * 42.0;
        ui.unclip();
        let content = y + y0 - b.y;
        self.follow(*b, content);
        ui.scroll(id, *b, content, &mut self.scroll, ink);
    }

    fn side(&mut self, ui: &mut Ui, b: &mut Rect, ink: Ink) {
        let mut list = b.cut_left(290.0);
        b.cut_left(18.0);
        ui.c.fill(rect(b.x - 9.0, b.y, 1.0, b.h), 0.0, ink.line());
        let h = list.cut_top(34.0);
        self.heading(ui, h.shift(10.0, 0.0), "Todas las apps", ink);
        self.whole_list(ui, list, ink, true);
        let s = b.cut_top(42.0);
        self.search_box(ui, s, ink, 14.0);
        let foot = b.cut_bottom(46.0);
        self.footer(ui, foot, ink);
        b.cut_top(10.0);
        if self.searching() {
            return self.found(ui, *b, ink);
        }
        let h = b.cut_top(32.0);
        self.heading(ui, h, "Fijadas", ink);
        let low = if self.recent.is_empty() { 0.0 } else { 34.0 + 48.0 * 2.0 };
        let mut q = b.cut_bottom(low);
        let v: Vec<App> = self.pinned.iter().take(5 * (b.h / 92.0) as usize).cloned().collect();
        self.grid(ui, *b, &v, 5, 92.0, 38.0, ink);
        if low > 0.0 {
            let h = q.cut_top(34.0);
            self.heading(ui, h, "Lo último que abriste", ink);
            self.recents(ui, q, 2, ink);
        }
    }

    fn column(&mut self, ui: &mut Ui, b: &mut Rect, ink: Ink) {
        let foot = b.cut_bottom(46.0);
        let s = b.cut_bottom(50.0);
        self.search_box(ui, rect(s.x, s.y + 2.0, s.w, 42.0), ink, 14.0);
        self.footer(ui, foot, ink);
        if self.searching() {
            return self.found(ui, *b, ink);
        }
        let v: Vec<App> = self.pinned.iter().take(8).cloned().collect();
        let h = b.cut_top(30.0);
        self.heading(ui, h.shift(6.0, 0.0), "Fijadas", ink);
        let rows = v.len().div_ceil(4) as f32 * 84.0;
        let g = b.cut_top(rows);
        self.grid(ui, g, &v, 4, 84.0, 36.0, ink);
        b.cut_top(6.0);
        self.whole_list(ui, *b, ink, false);
        b.cut_bottom(6.0);
    }

    /// The day, the weather and the music, next to the programs.
    fn mosaic(&mut self, ui: &mut Ui, b: &mut Rect, ink: Ink) {
        let foot = b.cut_bottom(46.0);
        self.footer(ui, foot, ink);
        b.cut_bottom(8.0);
        let mut left = b.cut_left(b.w * 0.42);
        b.cut_left(14.0);
        let d = world::data();
        let tile = |ui: &Ui, r: Rect| ui.c.fill(r, 18.0, ink.fill());

        // Today.
        let t = left.cut_top(150.0);
        tile(ui, t);
        ui.c.label(&format!("{}:{:02}", d.now.hour, d.now.minute), t.x + 18.0, t.y + 14.0, &Font::new("Segoe UI Variable Display", 54.0, 600).track(-20.0), ink.text, Align::Left);
        ui.c.label(&format!("{}, {} de {}", d.now.weekday_name(), d.now.day, d.now.month_name()), t.x + 20.0, t.y + 88.0, &Font::ui(14.0), ink.soft(), Align::Left);
        ui.after(60.0 - d.now.second as f32);
        if let Some(w) = &d.weather {
            ui.c.label(&format!("{:.0}° {}", w.temp, w.city), t.x + 20.0, t.y + 112.0, &Font::ui(14.0).weight(600), ink.text, Align::Left);
        }
        left.cut_top(12.0);

        // Music, or the recent files if nothing plays.
        let m = left.cut_top(100.0);
        tile(ui, m);
        let cover = m.inset(12.0);
        let cover = rect(cover.x, cover.y, cover.h, cover.h);
        if d.music.active {
            match &d.music.cover {
                Some(c) => ui.c.cover(c, cover, 11.0, 1.0),
                None => {
                    ui.c.fill(cover, 11.0, ink.fill());
                    ui.c.icon("\u{E8D6}", cover, 24.0, ink.soft());
                }
            }
            let x = cover.right() + 14.0;
            let w = m.right() - x - 14.0;
            ui.c.text(&d.music.title, rect(x, m.y + 14.0, w, 19.0), &Font::ui(14.0).weight(600), ink.text, Align::Left, VAlign::Middle);
            ui.c.text(&d.music.artist, rect(x, m.y + 33.0, w, 17.0), &Font::ui(12.0), ink.soft(), Align::Left, VAlign::Middle);
            music_buttons(ui, x - 8.0, m.y + 54.0, 34.0, d.music.playing, ink);
        } else {
            ui.c.icon("\u{E8D6}", cover, 24.0, ink.faint());
            ui.c.text("No suena nada", rect(cover.right() + 14.0, m.y, m.w, m.h), &TEXT, ink.soft(), Align::Left, VAlign::Middle);
        }
        left.cut_top(12.0);
        tile(ui, left);
        let mut l = left.inset(8.0);
        let h = l.cut_top(30.0);
        self.heading(ui, h.shift(10.0, 0.0), if self.recent.is_empty() { "Sin archivos recientes" } else { "Lo último que abriste" }, ink);
        self.recents(ui, l, 1, ink);

        // Search and programs.
        let s = b.cut_top(42.0);
        self.search_box(ui, s, ink, 14.0);
        b.cut_top(10.0);
        if self.searching() {
            return self.found(ui, *b, ink);
        }
        if self.all {
            let h = b.cut_top(34.0);
            if self.heading_with(ui, h, "Todas las apps", "Volver", ink) {
                self.all = false;
            }
            return self.whole_list(ui, *b, ink, true);
        }
        let h = b.cut_top(34.0);
        if self.heading_with(ui, h, "Fijadas", "Todas", ink) {
            self.all = true;
        }
        let v: Vec<App> = self.pinned.iter().take(4 * (b.h / 92.0) as usize).cloned().collect();
        self.grid(ui, *b, &v, 4, 92.0, 38.0, ink);
    }
}

/// Back, play and next. Used wherever there is music.
pub fn music_buttons(ui: &mut Ui, x: f32, y: f32, s: f32, playing: bool, ink: Ink) {
    use crate::sys::music::{Cmd, send};
    for (i, (g, c)) in [("\u{E892}", Cmd::Previous), (if playing { "\u{E769}" } else { "\u{E768}" }, Cmd::Toggle), ("\u{E893}", Cmd::Next)].into_iter().enumerate() {
        if ui.icon_button(ui::id(("music", i)), rect(x + i as f32 * (s + 2.0), y, s, s), g, s * 0.44, ink).clicked {
            send(c);
        }
    }
}

/// Opens or closes it next to the start button.
pub fn toggle() {
    if crate::desktop::launch() {
        return;
    }
    let m = velvet_core::mods::load().into_iter().find(|m| m.id == velvet_core::mods::START).unwrap_or_default();
    let place = crate::bar::place_of("start");
    let skin = skin_of(&m);
    popup::toggle("start", place, skin, Box::new(Start::new(&m)));
    crate::bar::redraw();
}
