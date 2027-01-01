//! The control centre: network, sound, brightness, music and shortcuts, in fifteen looks.
use crate::bar::{battery, volume_glyph};
use crate::popup::{self, Panel, Place};
use crate::skin::{self, Skin};
use crate::sys::{audio, brightness, net};
use crate::{apps, rules, wins, world};
use std::cell::Cell;
use velvet_core::mods::Mod;
use velvet_gfx::controls::Ink;
use velvet_gfx::ui::Id;
use velvet_gfx::{Align, Color, Font, GlassStyle, Rect, Ui, VAlign, rect, ui, window};

mod looks;
mod mac;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Shape {
    Grid,
    Bubbles,
    Bento,
    List,
    Mac,
    Gnome,
    Kde,
    Android,
    Galaxy,
    Iphone,
    /// Only one section, for the top bar of a full desktop.
    Page,
}

#[derive(Clone, Copy)]
enum Do {
    Wifi,
    Bluetooth,
    /// Windows and its programs, light or dark.
    Dark,
    Run(fn()),
    Pause,
    Open(&'static str),
}

struct Toggle {
    glyph: &'static str,
    name: &'static str,
    act: Do,
}

const fn t(glyph: &'static str, name: &'static str, act: Do) -> Toggle {
    Toggle { glyph, name, act }
}

const TOGGLES: [Toggle; 10] = [
    t("\u{E701}", "Wi-Fi", Do::Wifi),
    t("\u{E702}", "Bluetooth", Do::Bluetooth),
    t("\u{E709}", "Modo avión", Do::Open("ms-settings:network-airplanemode")),
    t("\u{E769}", "Pausar fondo", Do::Pause),
    t("\u{E708}", "Luz nocturna", Do::Open("ms-settings:nightlight")),
    t("\u{E8BE}", "Ahorro", Do::Open("ms-settings:batterysaver")),
    t("\u{E7F4}", "Proyectar", Do::Open("ms-settings-displays-topology:projection")),
    t("\u{E722}", "Captura", Do::Open("ms-screenclip:")),
    t("\u{E776}", "Accesibilidad", Do::Open("ms-settings:easeofaccess")),
    t("\u{EA8F}", "Avisos", Do::Open("ms-actioncenter:")),
];

pub struct Control {
    shape: Shape,
    side: bool,
    /// Loose blocks of glass, instead of one panel.
    loose: Option<GlassStyle>,
    plain: Skin,
    accent: Color,
    /// Corner of the panel.
    round: f32,
    height: f32,
    zoom: f32,
    mixer: bool,
    /// Page of the one that has pages.
    tab: usize,
    sessions: Vec<(audio::Session, String, String)>,
    read_at: f64,
    board: mac::Board,
}

thread_local! {
    static BRIGHT: Cell<Option<f32>> = const { Cell::new(None) };
}

/// For the reviewing pictures.
pub fn set_brightness_shown(v: Option<f32>) {
    BRIGHT.with(|b| b.set(v));
}

impl Control {
    pub fn new(m: &Mod, height: f32) -> Control {
        let own = Color::parse(&m.bar_color);
        let v = m.glass_blur as f32 / 100.0;
        let mut accent = skin::accent();
        let (shape, plain) = match m.theme() {
            "Estilo macOS" => (Shape::Mac, None),
            "Estilo GNOME" => (Shape::Gnome, Some(Color::hex(0x2F2F33))),
            "Estilo KDE" => (Shape::Kde, Some(Color::hex(0x2A2E33))),
            "Estilo Android" => (Shape::Android, Some(Color::hex(0x16181D))),
            "Estilo Galaxy" => (Shape::Galaxy, Some(Color::hex(0xDFE4EE))),
            "Estilo iPhone" => (Shape::Iphone, None),
            "Liquid Glass Burbujas" => (Shape::Bubbles, None),
            "Mosaico" => (Shape::Bento, None),
            "Velvet" => (Shape::Bento, Some(Color::hex(0x2B1220))),
            "Grafito" => (Shape::Grid, Some(Color::hex(0x202126))),
            "Sencillo Oscuro" => (Shape::Grid, Some(Color::hex(0x101012))),
            "Sencillo Claro" => (Shape::Grid, Some(Color::hex(0xF4F4F6))),
            "Lista Compacta" => (Shape::List, Some(Color::hex(0x17181C))),
            "Panel Lateral" => (Shape::List, None),
            _ => (Shape::Grid, None),
        };
        let side = m.theme() == "Panel Lateral";
        // Those of other systems come with their own blue.
        if let Some(c) = match shape {
            Shape::Mac | Shape::Iphone => Some(0x0A84FF),
            Shape::Gnome => Some(0x3584E4),
            Shape::Kde => Some(0x3DAEE9),
            Shape::Galaxy => Some(0x387AFF),
            _ => None,
        } {
            accent = Color::hex(c);
        }
        let round = match shape {
            Shape::Gnome => 32.0,
            Shape::Kde => 8.0,
            Shape::Android => 38.0,
            Shape::Galaxy => 36.0,
            _ => 24.0,
        };
        // The iPhone one is as large as a small phone; the rest, a discreet panel.
        let base = match shape {
            Shape::Iphone => 0.74,
            Shape::Mac => 1.0,
            _ => 0.84,
        };
        let glass = if shape == Shape::Mac { skin::piece_on_veil(v) } else { skin::piece(v) }.dye(own, v);
        let zoom = if m.panel_size > 0 { base * m.panel_size as f32 / 100.0 } else { base };
        Control {
            shape,
            side,
            accent,
            round,
            tab: 0,
            loose: (plain.is_none() && !side).then_some(glass),
            plain: match plain {
                Some(c) => Skin::plain(own.unwrap_or(c), v),
                None => Skin::of_panel(m),
            },
            height: height / zoom,
            zoom,
            mixer: false,
            sessions: vec![],
            read_at: -10.0,
            board: mac::Board::load(),
        }
    }

    /// The one that belongs to a full desktop, made of the same as the rest of it.
    pub fn of_desktop(s: &crate::desktop::Style, height: f32) -> Control {
        let c = Control::new(&Mod::default(), height);
        let (shape, loose) = if s.velvet { (Shape::Bento, None) } else { (Shape::Mac, Some(skin::piece_on_veil(s.solid))) };
        Control { shape, loose, plain: s.skin(), accent: s.accent, zoom: 1.0, height, ..c }
    }

    /// One section of it: 0 networks, 1 sound, 4 power.
    pub fn section(s: &crate::desktop::Style, tab: usize) -> Control {
        Control { shape: Shape::Page, loose: None, tab, ..Control::of_desktop(s, 600.0) }
    }

    /// A block of the panel's material, and the ink that reads on it.
    fn block(&self, ui: &mut Ui, r: Rect, k: f32, ink: Ink) -> Ink {
        match self.loose {
            Some(g) => Ink::new(ui.c.glass(r, k, &g), self.accent),
            None => {
                ui.c.fill(r, k, ink.text.fade(0.075));
                ink
            }
        }
    }

    fn state(&self, a: Do) -> (bool, String) {
        let n = net::get();
        let word = |on: Option<bool>| match on {
            Some(true) => "Activado".to_string(),
            Some(false) => "Desactivado".into(),
            None => "No disponible".into(),
        };
        match a {
            Do::Wifi if n.wifi.is_some() && !n.name.is_empty() => (true, n.name),
            Do::Wifi => (n.wifi_on == Some(true), word(n.wifi_on)),
            Do::Bluetooth => (n.bluetooth_on == Some(true), word(n.bluetooth_on)),
            Do::Pause => (rules::is_paused(), if rules::is_paused() { "En pausa".into() } else { "En marcha".into() }),
            Do::Dark => {
                let on = !crate::desktop::light_programs();
                (on, if on { "Activado" } else { "Desactivado" }.into())
            }
            Do::Open(_) | Do::Run(_) => (false, String::new()),
        }
    }

    fn run(&self, a: Do) {
        match a {
            Do::Wifi => net::toggle_wifi(),
            Do::Bluetooth => net::toggle_bluetooth(),
            Do::Pause => {
                rules::toggle();
            }
            Do::Dark => crate::desktop::turn_light(!crate::desktop::light_programs()),
            Do::Run(f) => {
                window::timer(0, false, move || {
                    popup::close_all();
                    f();
                });
            }
            Do::Open(u) => {
                window::timer(0, false, move || {
                    popup::close_all();
                    crate::open(u);
                });
            }
        }
    }

    /// Round button that lights up.
    fn round(&self, ui: &mut Ui, i: usize, r: Rect, ink: Ink, material: bool) {
        let t = &TOGGLES[i];
        let (on, _) = self.state(t.act);
        let (a, h, b) = ui.pressable(ui::id(("t", i)), r);
        let lit = ui.on(ui::id(("lit", i)), on);
        let k = b.h / 2.0;
        let ink = if material { self.block(ui, b, k, ink) } else { ink };
        if !material {
            ui.c.fill(b, k, ink.text.fade(0.13 + 0.07 * h));
        } else {
            ui.c.fill(b, k, ink.text.fade(0.10 * h));
        }
        ui.c.fill(b, k, ink.accent.fade(lit));
        ui.c.icon(t.glyph, b, b.h * 0.37, ink.text.mix(ink.accent.ink(), lit));
        if a.clicked {
            self.run(t.act);
        }
    }

    /// Wide button with its name and state.
    fn wide(&self, ui: &mut Ui, i: usize, r: Rect, ink: Ink) {
        let t = &TOGGLES[i];
        let (on, text) = self.state(t.act);
        let (a, h, b) = ui.pressable(ui::id(("t", i)), r);
        let lit = ui.on(ui::id(("lit", i)), on);
        ui.c.fill(b, 14.0, ink.text.fade(0.07 * h));
        let s = (b.h - 18.0).min(38.0);
        let c = rect(b.x + 9.0, b.cy() - s / 2.0, s, s);
        ui.c.fill(c, s / 2.0, ink.text.fade(0.13).mix(ink.accent, lit));
        ui.c.icon(t.glyph, c, s * 0.42, ink.text.mix(ink.accent.ink(), lit));
        let x = c.right() + 11.0;
        let w = b.right() - x - 6.0;
        if text.is_empty() {
            ui.c.text(t.name, rect(x, b.y, w, b.h), &Font::ui(13.0).weight(560), ink.text, Align::Left, VAlign::Middle);
        } else {
            ui.c.text(t.name, rect(x, b.cy() - 17.0, w, 17.0), &Font::ui(13.0).weight(560), ink.text, Align::Left, VAlign::Middle);
            ui.c.text(&text, rect(x, b.cy(), w, 16.0), &Font::ui(11.5), ink.soft(), Align::Left, VAlign::Middle);
        }
        if a.clicked {
            self.run(t.act);
        }
    }

    fn media(&self, ui: &mut Ui, r: Rect, ink: Ink, tall: bool) {
        let m = world::data().music;
        let pad = 14.0;
        if tall {
            let c = rect(r.x + pad, r.y + pad, 46.0, 46.0);
            self.cover(ui, c, 11.0, ink);
            let w = r.w - pad * 2.0;
            let y = c.bottom() + 9.0;
            ui.c.text(if m.active { &m.title } else { "Nada sonando" }, rect(r.x + pad, y, w, 18.0), &Font::ui(13.5).weight(620), ink.text, Align::Left, VAlign::Middle);
            ui.c.text(&m.artist, rect(r.x + pad, y + 18.0, w, 16.0), &Font::ui(11.5), ink.soft(), Align::Left, VAlign::Middle);
            crate::start::music_buttons(ui, r.cx() - 55.0, r.bottom() - 46.0, 36.0, m.playing, ink);
        } else {
            let s = r.h - 2.0 * pad;
            let c = rect(r.x + pad, r.y + pad, s, s);
            self.cover(ui, c, 11.0, ink);
            let x = c.right() + 13.0;
            let w = r.right() - x - 126.0;
            ui.c.text(if m.active { &m.title } else { "Nada sonando" }, rect(x, r.cy() - 18.0, w, 18.0), &Font::ui(13.5).weight(620), ink.text, Align::Left, VAlign::Middle);
            ui.c.text(&m.artist, rect(x, r.cy() + 1.0, w, 16.0), &Font::ui(11.5), ink.soft(), Align::Left, VAlign::Middle);
            crate::start::music_buttons(ui, r.right() - 122.0, r.cy() - 18.0, 36.0, m.playing, ink);
        }
        if m.playing && m.length > 0.0 {
            ui.after(1.0);
        }
    }

    fn cover(&self, ui: &Ui, r: Rect, k: f32, ink: Ink) {
        match world::read(|d| d.music.cover.clone()) {
            Some(c) => ui.c.cover(&c, r, k, 1.0),
            None => {
                ui.c.fill(r, k, ink.text.fade(0.10));
                ui.c.icon("\u{E8D6}", r, r.h * 0.42, ink.soft());
            }
        }
    }

    fn volume(&mut self, ui: &mut Ui, r: Rect, ink: Ink, material: bool) {
        let (v, muted) = world::read(|d| (d.pc.volume, d.pc.muted));
        let shown = if muted { 0.0 } else { v };
        let (new, icon) = self.thick(ui, ui::id("vol"), r, shown, volume_glyph(v, muted), ink, material);
        if let Some(n) = new {
            if muted {
                audio::set_mute(false);
            }
            audio::set_volume(n);
        } else if icon {
            audio::set_mute(!muted);
        }
    }

    fn brightness(&mut self, ui: &mut Ui, r: Rect, ink: Ink, material: bool) {
        let Some(v) = BRIGHT.with(|b| b.get()) else { return };
        let (new, _) = self.thick(ui, ui::id("bri"), r, v, "\u{E706}", ink, material);
        if let Some(n) = new {
            BRIGHT.with(|b| b.set(Some(n)));
            brightness::set(n);
        }
    }

    /// A slider as big as a finger: the fill is the value. Returns the new value, or that its icon was pressed.
    #[allow(clippy::too_many_arguments)]
    fn thick(&self, ui: &mut Ui, id: Id, r: Rect, v: f32, glyph: &str, ink: Ink, material: bool) -> (Option<f32>, bool) {
        let up = r.h > r.w;
        let k = (r.w.min(r.h) / 2.0).min(22.0);
        let a = ui.area(id, r);
        let mut out = None;
        let moved = ui.mouse.is_some_and(|(x, y)| (x - ui.press.0).abs() + (y - ui.press.1).abs() > 3.0);
        let at_icon = if up { ui.press.1 > r.bottom() - r.w } else { ui.press.0 < r.x + r.h };
        if a.held && (moved || !at_icon) && let Some((x, y)) = ui.mouse {
            out = Some(if up { (r.bottom() - y) / r.h } else { (x - r.x) / r.w }.clamp(0.0, 1.0));
        } else if a.hover && ui.wheel != 0.0 {
            out = Some((v + ui.wheel * 0.05).clamp(0.0, 1.0));
        }
        let v = out.unwrap_or(v);
        let s = ui.spring(ui::id((id, "v")), v, if a.held { 0.08 } else { 0.22 }, 1.0).clamp(0.0, 1.0);
        let push = ui.on(ui::id((id, "in")), a.held);
        let r = r.inset(-1.5 * push);
        let ink = if material { self.block(ui, r, k, ink) } else { ink };
        ui.c.layer_round(r, k, 1.0);
        if !material {
            ui.c.fill(r, 0.0, ink.text.fade(0.13));
        }
        let fill = if up { rect(r.x, r.bottom() - r.h * s, r.w, r.h * s) } else { rect(r.x, r.y, r.w * s, r.h) };
        let white = if ink.on_dark() { Color::WHITE.a(0.94) } else { Color::WHITE };
        ui.c.fill(fill, 0.0, if ink.on_dark() { white } else { ink.accent });
        ui.c.unlayer();
        // The icon changes ink where the fill covers it.
        let g = if up { rect(r.x, r.bottom() - r.w, r.w, r.w) } else { rect(r.x, r.y, r.h, r.h) };
        let size = r.w.min(r.h) * 0.38;
        let over = if ink.on_dark() { Color::hex(0x1C1C20) } else { ink.accent.ink() };
        let rest = if up { rect(r.x, r.y, r.w, r.h - fill.h) } else { rect(fill.right(), r.y, r.w - fill.w, r.h) };
        for (part, c) in [(rest, ink.text), (fill, over)] {
            ui.clip(part);
            ui.c.icon(glyph, g, size, c);
            ui.unclip();
        }
        (out, a.clicked && at_icon && !moved)
    }

    fn foot(&mut self, ui: &mut Ui, r: Rect, ink: Ink) {
        let (b, c) = world::read(|d| (d.pc.battery, d.pc.charging));
        let mut x = r.x + 6.0;
        if let Some(b) = b {
            battery(ui, rect(x, r.cy() - 6.0, 24.0, 12.0), b, c, ink.text);
            x += 32.0;
            ui.c.text(&format!("{:.0} %", b * 100.0), rect(x, r.y, 60.0, r.h), &Font::ui(12.5).weight(560), ink.text, Align::Left, VAlign::Middle);
        }
        let b = rect(r.right() - 34.0, r.cy() - 17.0, 34.0, 34.0);
        if ui.icon_button(ui::id("cfg"), b, "\u{E713}", 15.0, ink).clicked {
            self.run(Do::Open("ms-settings:"));
        }
        if ui.icon_button(ui::id("mix"), b.shift(-38.0, 0.0), if self.mixer { "\u{E70D}" } else { "\u{E9E9}" }, 15.0, ink).clicked {
            self.mixer = !self.mixer;
        }
    }

    /// Volume of each program that has sound.
    fn mixer(&mut self, ui: &mut Ui, r: Rect, ink: Ink) {
        if ui.time - self.read_at > 1.0 {
            self.read_at = ui.time;
            self.sessions = audio::sessions()
                .into_iter()
                .filter_map(|s| {
                    let exe = wins::exe_of_pid(s.pid)?;
                    Some((s, apps::file_name_of(&exe), exe.to_string_lossy().into_owned()))
                })
                .collect();
        }
        ui.after(1.0);
        ui.c.text("Volumen de cada app", rect(r.x + 4.0, r.y, r.w, 26.0), &Font::ui(12.5).weight(600), ink.text, Align::Left, VAlign::Middle);
        if self.sessions.is_empty() {
            ui.c.text("Ninguna app tiene sonido abierto", rect(r.x, r.y + 30.0, r.w, 40.0), &Font::ui(12.5), ink.soft(), Align::Center, VAlign::Middle);
        }
        for i in 0..self.sessions.len().min(((r.h - 30.0) / 44.0) as usize) {
            let (s, name, exe) = &self.sessions[i];
            let l = rect(r.x, r.y + 30.0 + i as f32 * 44.0, r.w, 44.0);
            let ic = rect(l.x + 4.0, l.cy() - 12.0, 24.0, 24.0);
            match apps::icon(exe) {
                Some(p) => ui.c.image(&p, ic, 1.0),
                None => crate::bar::letter(ui, ic, name, ink.text),
            }
            ui.c.text(name, rect(ic.right() + 10.0, l.y + 2.0, l.w - 50.0, 18.0), &Font::ui(12.0), ink.text, Align::Left, VAlign::Middle);
            let pid = s.pid;
            if let Some(v) = ui.slider(ui::id(("s", pid)), rect(ic.right() + 3.0, l.y + 18.0, l.w - 36.0, 22.0), s.volume, ink) {
                self.sessions[i].0.volume = v;
                audio::set_session_volume(pid, v);
            }
        }
    }

    fn mixer_height(&self) -> f32 {
        36.0 + self.sessions.len().clamp(1, 6) as f32 * 44.0 + if self.loose.is_some() { 20.0 } else { 0.0 }
    }
}

const GAP: f32 = 10.0;

impl Panel for Control {
    fn veil(&self) -> bool {
        self.shape == Shape::Mac
    }

    fn zoom(&self) -> f32 {
        self.zoom
    }

    fn size(&mut self, ui: &mut Ui) -> (f32, f32) {
        let bright = BRIGHT.with(|b| b.get()).is_some() as u8 as f32;
        let more = if self.mixer && !matches!(self.shape, Shape::Kde | Shape::Page) { self.mixer_height() + GAP } else { 0.0 };
        let more = ui.spring(ui::id("more"), more, 0.28, 1.0).round();
        let pad = if self.loose.is_some() { 0.0 } else { 14.0 };
        let (w, h) = match self.shape {
            Shape::Grid => (348.0, 164.0 + GAP + 56.0 + (56.0 + GAP) * bright + GAP + 60.0 + GAP + 42.0),
            Shape::Bubbles => (348.0, 2.0 * (76.0 + 12.0) + 84.0 + GAP + 56.0 + (56.0 + GAP) * bright + GAP + 42.0),
            Shape::Bento => (384.0, 84.0 + GAP + 186.0 + GAP + 60.0 + GAP + 42.0),
            Shape::List if self.side => return (360.0, self.height),
            Shape::Mac => self.mac_size(ui, bright > 0.0),
            Shape::Gnome | Shape::Kde | Shape::Android | Shape::Galaxy | Shape::Iphone | Shape::Page => self.look_size(bright),
            Shape::List => (324.0, 9.0 * 46.0 + 84.0 + GAP + 44.0 * (1.0 + bright) + GAP * (1.0 + bright) + 42.0),
        };
        (w + 2.0 * pad, h + 2.0 * pad + more)
    }

    fn paint(&mut self, ui: &mut Ui, r: Rect, _: &Skin) {
        let loose = self.loose.is_some();
        // All the blocks show the same face. Kept apart: what is behind may change while it is open.
        let own = self.loose;
        if let Some(g) = &mut self.loose {
            g.face = Some(ui.c.glass_face(r, g));
        }
        let ink = if loose { Ink::new(Color::WHITE, self.accent) } else { Ink::new(self.plain.panel(&mut ui.c, r, if self.shape == Shape::Page { 18.0 } else { self.round }), self.accent) };
        let mut b = if loose { r } else { r.inset(14.0) };
        let bright = BRIGHT.with(|b| b.get()).is_some();
        match self.shape {
            Shape::Grid => {
                let top = b.cut_top(164.0);
                let half = (top.w - GAP) / 2.0;
                let l = rect(top.x, top.y, half, top.h);
                let i = self.block(ui, l, 26.0, ink);
                for n in 0..4 {
                    let s = 58.0;
                    let g = (l.w - 2.0 * s) / 3.0;
                    let v = (l.h - 2.0 * s) / 3.0;
                    self.round(ui, n, rect(l.x + g + (n % 2) as f32 * (s + g), l.y + v + (n / 2) as f32 * (s + v), s, s), i, false);
                }
                let m = rect(l.right() + GAP, top.y, half, top.h);
                let i = self.block(ui, m, 26.0, ink);
                self.media(ui, m, i, true);
                b.cut_top(GAP);
                self.sliders(ui, &mut b, ink, bright, 56.0);
                let row = b.cut_top(60.0);
                let w = (row.w - 5.0 * 8.0) / 6.0;
                for n in 0..6 {
                    let s = w.min(row.h);
                    self.round(ui, 4 + n, rect(row.x + n as f32 * (w + 8.0), row.cy() - s / 2.0, w, s), ink, loose);
                }
                b.cut_top(GAP);
            }
            Shape::Bubbles => {
                // Drops that nearly touch.
                for n in 0..8 {
                    let s = 76.0;
                    let g = (b.w - 4.0 * s) / 3.0;
                    let r = rect(b.x + (n % 4) as f32 * (s + g), b.y + (n / 4) as f32 * (s + 12.0), s, s);
                    self.round(ui, n, r, ink, true);
                }
                b.cut_top(2.0 * 88.0);
                let m = b.cut_top(84.0);
                let i = self.block(ui, m, 42.0, ink);
                self.media(ui, m.pad(8.0, 0.0), i, false);
                b.cut_top(GAP);
                self.sliders(ui, &mut b, ink, bright, 56.0);
            }
            Shape::Bento => {
                let m = b.cut_top(84.0);
                let i = self.block(ui, m, 22.0, ink);
                self.media(ui, m, i, false);
                b.cut_top(GAP);
                let mid = b.cut_top(186.0);
                let bars = if bright { 2.0 } else { 1.0 };
                let sw = 76.0;
                let left = rect(mid.x, mid.y, mid.w - bars * (sw + GAP), mid.h);
                for n in 0..3 {
                    let h = (left.h - 2.0 * GAP) / 3.0;
                    let q = rect(left.x, left.y + n as f32 * (h + GAP), left.w, h);
                    let i = self.block(ui, q, 20.0, ink);
                    self.wide(ui, [0, 1, 3][n], q, i);
                }
                self.volume(ui, rect(left.right() + GAP, mid.y, sw, mid.h), ink, loose);
                if bright {
                    self.brightness(ui, rect(left.right() + sw + 2.0 * GAP, mid.y, sw, mid.h), ink, loose);
                }
                b.cut_top(GAP);
                let row = b.cut_top(60.0);
                let w = (row.w - 5.0 * GAP) / 6.0;
                for (n, i) in [2, 4, 5, 6, 7, 9].into_iter().enumerate() {
                    let s = w.min(row.h);
                    self.round(ui, i, rect(row.x + n as f32 * (w + GAP), row.cy() - s / 2.0, w, s), ink, loose);
                }
                b.cut_top(GAP);
            }
            Shape::Mac | Shape::Gnome | Shape::Kde | Shape::Android | Shape::Galaxy | Shape::Iphone | Shape::Page => self.look(ui, &mut b, ink, bright),
            Shape::List => {
                let m = b.cut_top(84.0);
                let i = self.block(ui, m, 18.0, ink);
                self.media(ui, m, i, false);
                b.cut_top(GAP);
                self.sliders(ui, &mut b, ink, bright, 44.0);
                for n in 0..9 {
                    let q = b.cut_top(46.0);
                    self.wide(ui, if n == 8 { 9 } else { n }, q, ink);
                }
                if self.side {
                    let f = b.cut_bottom(42.0);
                    self.foot(ui, f, ink);
                    if b.h > 120.0 {
                        b.cut_top(GAP);
                        self.mixer(ui, b, ink);
                    }
                    return;
                }
            }
        }
        if matches!(self.shape, Shape::Grid | Shape::Bubbles | Shape::Bento | Shape::List) {
            let mut f = b.cut_top(42.0);
            let i = if loose { self.block(ui, f, 21.0, ink) } else { ink };
            if loose {
                f = f.pad(8.0, 0.0);
            }
            self.foot(ui, f, i);
        }
        if b.h > 20.0 && !matches!(self.shape, Shape::Kde | Shape::Page) {
            b.cut_top(GAP);
            let i = if loose { self.block(ui, b, 22.0, ink) } else { ink };
            ui.clip(b);
            self.mixer(ui, if loose { b.inset(12.0) } else { b }, i);
            ui.unclip();
        }
        self.loose = own;
    }
}

impl Control {
    fn sliders(&mut self, ui: &mut Ui, b: &mut Rect, ink: Ink, bright: bool, h: f32) {
        let loose = self.loose.is_some();
        let s = b.cut_top(h);
        self.volume(ui, s, ink, loose);
        b.cut_top(GAP);
        if bright {
            let s = b.cut_top(h);
            self.brightness(ui, s, ink, loose);
            b.cut_top(GAP);
        }
    }
}

/// A section on its own, in a full desktop.
pub fn section(place: Place, name: &str, tab: usize) {
    let Some(s) = crate::desktop::style() else { return };
    net::refresh();
    let c = Control::section(&s, tab);
    popup::toggle(name, place, c.plain, Box::new(c));
}

pub fn toggle(place: Place) {
    let m = velvet_core::mods::load().into_iter().find(|m| m.id == velvet_core::mods::CONTROL).unwrap_or_default();
    let Some(mon) = skin::monitor_at(place.anchor.cx(), place.anchor.cy()) else { return };
    let style = crate::desktop::style();
    let place = if style.is_none() && m.theme() == "Panel Lateral" { Place { anchor: rect(mon.work.right() - 1.0, mon.work.cy(), 1.0, 1.0), edge: 2, gap: 10.0 } } else { place };
    net::refresh();
    brightness::ask(|b| {
        BRIGHT.with(|x| x.set(b));
        popup::redraw_all();
    });
    let h = mon.work.h / mon.scale - 20.0;
    let c = style.map_or_else(|| Control::new(&m, h), |s| Control::of_desktop(&s, h));
    popup::toggle("control", place, c.plain, Box::new(c));
    crate::bar::redraw();
}
