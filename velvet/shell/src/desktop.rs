//! The two full desktops, GlassOS and Escritorio Velvet: a bar at the top, a dock at the bottom, the grid of apps and the
//! quick search. What they change of Windows (light or dark, wallpaper) is written down and put back when they end.
use crate::bar::{self, Act, Status};
use crate::popup::{self, Entry, Place};
use crate::skin::{self, Skin};
use crate::start::Start;
use crate::sys::user::{self, Power};
use crate::tasks::{self, Item};
use crate::world::{self, Topic};
use crate::{apps, find, monitors, monitors::Monitor, taskbar};
use serde::{Deserialize, Serialize};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use velvet_core::mods::{self, Mod};
use velvet_gfx::controls::{Ink, TextField};
use velvet_gfx::window::{self, Kind, View, Window, post};
use velvet_gfx::{Align, Color, Face, Font, GlassStyle, Rect, Ui, VAlign, rect, ui};
use windows::Win32::Foundation::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{HSTRING, w};

pub mod views;

/// Material and colours, the same for every piece.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub velvet: bool,
    pub dark: bool,
    pub solid: f32,
    pub base: Color,
    pub accent: Color,
}

impl Style {
    pub fn of(m: &Mod) -> Style {
        let base = Color::hex(match m.theme() {
            "Grafito" => 0x23252B,
            "Medianoche" => 0x121A36,
            "Aurora" => 0x22193F,
            "Océano" => 0x0C2F40,
            "Bosque" => 0x162A1F,
            "Atardecer" => 0x3A1F2B,
            "Blanco" => 0xF6F7F9,
            _ => 0x0E0F12,
        });
        let velvet = m.id == mods::DESKTOP;
        let own = mods::ACCENTS.iter().find(|a| a.0 == m.desk_accent).and_then(|a| Color::parse(a.1));
        Style {
            velvet,
            dark: if velvet { base.luma() < 0.5 } else { m.theme().contains("Oscuro") },
            solid: m.glass_blur as f32 / 100.0,
            base,
            accent: own.unwrap_or(if velvet { Color::hex(0xFF6A45) } else { skin::accent() }),
        }
    }

    /// The glass of this desktop at that opacity; `size` is the short side of what it is for.
    pub fn glass(&self, v: f32, size: f32) -> GlassStyle {
        let (c, face) = if self.dark { (Color::hex(0x14151A), Face::Dark) } else { (Color::WHITE, Face::Light) };
        // Almost clear, what reads on it depends on the wallpaper and no longer on the theme.
        GlassStyle { face: (v > 0.3).then_some(face), ..GlassStyle::REGULAR }.sized(size).solid(v).tint(c.a(0.62 * v))
    }

    pub fn skin(&self) -> Skin {
        if self.velvet { Skin::Solid(self.base) } else { Skin::Glass(self.glass(self.solid, 300.0)) }
    }
}

// ---------- The bar at the top ----------

enum Piece {
    Mark,
    Text(String, u16),
    Icon(&'static str),
    Battery,
    Spaces,
}

pub struct Top {
    pub style: Style,
    pub app: String,
    pub status: Status,
    /// Windows' desktops: how many, and the one in view.
    pub spaces: (usize, usize),
    /// Menu open right now: passing over another name opens that one.
    pub open: Option<String>,
    pub places: Vec<(String, Rect)>,
}

const MENUS: [&str; 5] = ["Archivo", "Edición", "Ver", "Ventana", "Ayuda"];

impl Top {
    pub fn new(style: Style) -> Top {
        Top { style, app: "Escritorio".into(), status: Status::default(), spaces: (1, 0), open: None, places: vec![] }
    }

    pub fn height(&self) -> f32 {
        if self.style.velvet { 38.0 } else { 30.0 }
    }

    fn width(&self, ui: &Ui, p: &Piece) -> f32 {
        match p {
            Piece::Mark => 34.0,
            Piece::Text(t, w) => ui.c.measure(t, &Font::ui(13.0).weight(*w), 260.0).0 + 20.0,
            Piece::Icon(_) => 32.0,
            Piece::Battery => 38.0,
            Piece::Spaces => self.spaces.0 as f32 * 16.0 + 42.0,
        }
    }

    /// Returns what was clicked, with its place.
    pub fn paint(&mut self, ui: &mut Ui) -> Vec<(String, Rect)> {
        let (full, h) = (ui.c.bounds(), 34.0f32.min(self.height()));
        let s = &self.status;
        let mut left: Vec<(String, Piece)> = vec![("logo".into(), Piece::Mark)];
        if self.style.velvet {
            left.push(("spaces".into(), Piece::Spaces));
        }
        left.push(("app".into(), Piece::Text(self.app.clone(), 650)));
        if !self.style.velvet {
            left.extend(MENUS.iter().map(|m| (m.to_string(), Piece::Text(m.to_string(), 450))));
        }
        let mut right: Vec<(String, Piece)> = vec![("hidden".into(), Piece::Icon("\u{E972}"))];
        if s.battery.is_some() {
            right.push(("battery".into(), Piece::Battery));
        }
        right.push(("network".into(), Piece::Icon(bar::net_glyph(s))));
        right.push(("volume".into(), Piece::Icon(bar::volume_glyph(s.volume, s.muted))));
        right.push(("windows".into(), Piece::Icon("\u{E7C4}")));
        right.push(("search".into(), Piece::Icon("\u{E721}")));
        right.push(("quick".into(), Piece::Icon("\u{E9E9}")));
        right.push(("clock".into(), Piece::Text(format!("{}   {}", s.date, s.time), 600)));
        let (lw, rw) = (left.iter().map(|p| self.width(ui, &p.1)).sum::<f32>(), right.iter().map(|p| self.width(ui, &p.1)).sum::<f32>());

        let ink = if self.style.velvet {
            // Two tabs that hang from the corners, like the island in the middle.
            for run in [(-40.0, lw + 14.0), (full.w - rw - 14.0, full.w + 40.0)] {
                ui.c.shape(&crate::island::outline(&[(run.0, run.1, h, 16.0)], 14.0), 0.0, self.style.base);
                ui.shapes.push((rect(run.0 - 16.0, 0.0, run.1 - run.0 + 32.0, h + 2.0), 0.0));
            }
            self.style.base.ink()
        } else {
            // A strip of glass from side to side, with its edges out of sight.
            let (v, flat) = (self.style.solid, GlassStyle { refraction: 0.0, dispersion: 0.0, specular: 0.0, rim: 0.0, rim_shade: 0.0, edge: 0.0, shadow: (0.0, 1.0, 0.0), ..self.style.glass(self.style.solid, 160.0) });
            let ink = ui.c.glass(rect(-40.0, -40.0, full.w + 80.0, full.h + 40.0), 0.0, &flat);
            ui.c.fill(full, 0.0, velvet_gfx::canvas::Paint::down(full, ink.ink().a(0.22 * (1.0 - v)), ink.ink().a(0.0)));
            ui.c.fill(rect(0.0, full.h - 1.0, full.w, 1.0), 0.0, ink.fade(0.10 * v));
            ink
        };
        let ink = Ink::new(ink, self.style.accent);
        self.places.clear();
        let mut hit = vec![];
        self.row(ui, &left, 7.0, h, ink, &mut hit);
        self.row(ui, &right, full.w - rw - 7.0, h, ink, &mut hit);
        hit
    }

    fn row(&mut self, ui: &mut Ui, list: &[(String, Piece)], mut x: f32, h: f32, ink: Ink, hit: &mut Vec<(String, Rect)>) {
        for (key, p) in list {
            let w = self.width(ui, p);
            let r = rect(x, 0.0, w, h);
            x += w;
            if let Piece::Spaces = p {
                self.dots(ui, r, ink, hit);
                continue;
            }
            self.places.push((key.clone(), r));
            let (a, over, _) = ui.pressable(ui::id(("top", key)), r);
            ui.hand = false;
            let open = self.open.as_ref() == Some(key);
            ui.c.fill(r.pad(1.0, 3.0), 7.0, ink.text.fade(0.13 * over.max(open as u8 as f32)));
            match p {
                Piece::Mark => bar::start_mark(ui, r.center(15.0, 15.0), if self.style.velvet { ink.accent } else { ink.text }, ink.text, over),
                Piece::Text(t, weight) => ui.c.text(t, r, &Font::ui(13.0).weight(*weight), ink.text, Align::Center, VAlign::Middle),
                Piece::Icon(g) => ui.c.icon(g, r, if *g == "\u{E972}" { 11.0 } else { 15.0 }, ink.text),
                Piece::Battery => bar::battery(ui, r.center(22.0, 11.0), self.status.battery.unwrap_or(0.0), self.status.charging, ink.text),
                Piece::Spaces => {}
            }
            let menu = is_menu(key);
            if a.clicked || (menu && a.hover && !open && self.open.is_some()) {
                hit.push((key.clone(), r));
            }
        }
    }

    /// One mark for each desktop; the one in view is long.
    fn dots(&mut self, ui: &mut Ui, r: Rect, ink: Ink, hit: &mut Vec<(String, Rect)>) {
        let mut x = r.x + 6.0;
        for i in 0..self.spaces.0 {
            let on = ui.on(ui::id(("space", i)), i == self.spaces.1);
            let w = 16.0 + 14.0 * on;
            let b = rect(x, r.y, w, r.h);
            let a = ui.area(ui::id(("go", i)), b);
            let k = ui.on(ui::id(("goh", i)), a.hover);
            let len = 7.0 + 15.0 * on;
            ui.c.fill(rect(b.cx() - len / 2.0, r.cy() - 3.5, len, 7.0), 3.5, ink.text.fade(0.35 + 0.35 * k).mix(ink.accent, on));
            if a.clicked {
                hit.push((format!("space:{i}"), b));
            }
            x += w;
        }
        let b = rect(x, r.y, 20.0, r.h);
        let a = ui.area(ui::id("more"), b);
        let k = ui.on(ui::id("moreh"), a.hover);
        ui.c.icon("\u{E710}", b, 10.0, ink.text.fade(0.4 + 0.6 * k));
        if a.clicked {
            hit.push(("space:+".into(), b));
        }
    }
}

fn is_menu(key: &str) -> bool {
    matches!(key, "logo" | "app") || MENUS.contains(&key)
}

/// What each name of the bar opens. The keys go to the program that was in front.
pub fn entries(key: &str, app: &str, target: isize) -> Vec<Entry> {
    let item = |text: &str, hint: &str, run: Rc<dyn Fn()>| Entry::Item { glyph: "", text: text.into(), hint: hint.into(), on: false, run };
    let open = |text: &str, what: &'static str| item(text, "", Rc::new(move || crate::open(what)));
    let power = |text: &str, p: Power| item(text, "", Rc::new(move || user::power(p)));
    let keys = |text: &str, hint: &str, k: &'static [VIRTUAL_KEY]| {
        item(
            text,
            hint,
            Rc::new(move || {
                if target != 0 {
                    tasks::activate(target);
                }
                window::timer(90, false, || tasks::press(k));
            }),
        )
    };
    match key {
        "logo" => vec![
            item("Ajustes de Velvet Desktop", "", Rc::new(|| crate::open_app(""))),
            open("Acerca de este equipo", "ms-settings:about"),
            Entry::Line,
            open("Configuración de Windows", "ms-settings:"),
            open("Microsoft Store", "ms-windows-store:"),
            open("Administrador de tareas", "taskmgr.exe"),
            Entry::Line,
            power("Suspender", Power::Sleep),
            power("Reiniciar", Power::Restart),
            power("Apagar", Power::Off),
            Entry::Line,
            power("Bloquear", Power::Lock),
            power("Cerrar sesión", Power::SignOut),
        ],
        "app" => vec![
            item(&format!("Ocultar {app}"), "", Rc::new(move || tasks::minimize(target))),
            Entry::Line,
            item(&format!("Salir de {app}"), "Alt F4", Rc::new(move || tasks::close(target))),
        ],
        "Archivo" => vec![
            keys("Nueva ventana", "Ctrl N", &[VK_CONTROL, VK_N]),
            keys("Nueva pestaña", "Ctrl T", &[VK_CONTROL, VK_T]),
            keys("Abrir", "Ctrl O", &[VK_CONTROL, VK_O]),
            Entry::Line,
            keys("Guardar", "Ctrl S", &[VK_CONTROL, VK_S]),
            keys("Guardar como", "Ctrl Mayús S", &[VK_CONTROL, VK_SHIFT, VK_S]),
            keys("Cerrar pestaña", "Ctrl W", &[VK_CONTROL, VK_W]),
            Entry::Line,
            keys("Imprimir", "Ctrl P", &[VK_CONTROL, VK_P]),
        ],
        "Edición" => vec![
            keys("Deshacer", "Ctrl Z", &[VK_CONTROL, VK_Z]),
            keys("Rehacer", "Ctrl Y", &[VK_CONTROL, VK_Y]),
            Entry::Line,
            keys("Cortar", "Ctrl X", &[VK_CONTROL, VK_X]),
            keys("Copiar", "Ctrl C", &[VK_CONTROL, VK_C]),
            keys("Pegar", "Ctrl V", &[VK_CONTROL, VK_V]),
            keys("Seleccionar todo", "Ctrl A", &[VK_CONTROL, VK_A]),
            Entry::Line,
            keys("Buscar", "Ctrl F", &[VK_CONTROL, VK_F]),
            keys("Emojis y símbolos", "Win .", &[VK_LWIN, VK_OEM_PERIOD]),
        ],
        "Ver" => vec![
            keys("Acercar", "Ctrl +", &[VK_CONTROL, VK_OEM_PLUS]),
            keys("Alejar", "Ctrl −", &[VK_CONTROL, VK_OEM_MINUS]),
            keys("Tamaño real", "Ctrl 0", &[VK_CONTROL, VK_0]),
            Entry::Line,
            keys("Actualizar", "F5", &[VK_F5]),
            keys("Pantalla completa", "F11", &[VK_F11]),
        ],
        "Ventana" => vec![
            item("Minimizar", "", Rc::new(move || tasks::minimize(target))),
            item(
                "Maximizar o restaurar",
                "",
                Rc::new(move || unsafe {
                    let h = HWND(target as _);
                    let _ = ShowWindow(h, if IsZoomed(h).as_bool() { SW_RESTORE } else { SW_MAXIMIZE });
                }),
            ),
            Entry::Line,
            keys("Ajustar a la izquierda", "Win ←", &[VK_LWIN, VK_LEFT]),
            keys("Ajustar a la derecha", "Win →", &[VK_LWIN, VK_RIGHT]),
            Entry::Line,
            item("Ver todas las ventanas", "", Rc::new(views::overview)),
            keys("Mostrar el escritorio", "Win D", &[VK_LWIN, VK_D]),
        ],
        _ => vec![keys(&format!("Ayuda de {app}"), "F1", &[VK_F1]), open("Consejos de Windows", "ms-get-started:")],
    }
}

// ---------- The dock ----------

pub struct Dock {
    pub style: Style,
    size: f32,
    magnify: bool,
    pub items: Vec<Item>,
    pub trash_full: bool,
    waiting: Vec<(String, f64)>,
    /// What is being moved and where inside of it it was taken.
    drag: Option<(String, f32)>,
    /// Where the pointer was last, for the way back to rest.
    last: f32,
    panel: Rect,
    pub places: Vec<(String, Rect)>,
}

const AIR: f32 = 8.0;

impl Dock {
    pub fn new(m: &Mod) -> Dock {
        Dock {
            style: Style::of(m),
            size: (m.dock_icon_size as f32).clamp(32.0, 72.0),
            magnify: m.dock_magnify != Some(false),
            items: vec![],
            trash_full: false,
            waiting: vec![],
            drag: None,
            last: 0.0,
            panel: Rect::default(),
            places: vec![],
        }
    }

    fn margin(&self) -> f32 {
        if self.style.velvet { 0.0 } else { 8.0 }
    }

    /// What it takes from the windows.
    pub fn thickness(&self) -> f32 {
        self.size + 2.0 * AIR + 6.0 + 2.0 * self.margin()
    }

    /// Room for the big icons and their name.
    pub fn height(&self) -> f32 {
        self.thickness() + self.size * 0.6 + 46.0
    }

    pub fn paint(&mut self, ui: &mut Ui) -> Vec<Act> {
        let full = ui.c.bounds();
        let cell = self.size + 10.0;
        let mut acts = vec![];
        let mut keys: Vec<String> = self.items.iter().map(|i| i.key.clone()).collect();
        let pins = self.items.iter().filter(|i| i.pinned).count();

        // While one is moved, the rest make room.
        let bx = full.cx() - (keys.len() as f32 * cell + 2.0 * cell + 15.0) / 2.0;
        let mut drop_at = None;
        if let (Some((k, grab)), Some((mx, _))) = (self.drag.clone(), ui.mouse)
            && let Some(from) = keys.iter().position(|x| *x == k)
        {
            let limit = if self.items[from].pinned { pins.saturating_sub(1) } else { pins };
            let to = (((mx - grab - bx - cell) / cell).round().max(0.0) as usize).min(limit);
            let k = keys.remove(from);
            keys.insert(to, k);
            drop_at = Some(to);
        }
        keys.insert(0, "launcher".into());
        keys.push("trash".into());

        // Growing under the pointer, like a wave.
        let inside = ui.mouse.is_some_and(|(x, y)| self.panel.contains(x, y.min(self.panel.bottom() - 1.0)) || self.places.iter().any(|p| p.1.contains(x, y)));
        if let Some((x, _)) = ui.mouse.filter(|_| inside) {
            self.last = x;
        }
        let k = ui.on(ui::id("near"), inside && self.magnify && self.drag.is_none());
        let gap = |i: usize| if i + 1 == keys.len() { 15.0 } else { 0.0 };
        let mut at = bx;
        let base: Vec<f32> = (0..keys.len())
            .map(|i| {
                at += gap(i) + cell;
                at - cell / 2.0
            })
            .collect();
        let wave = |c: f32| 1.0 + 0.42 * k * ((self.last - c).abs() / (cell * 2.7)).min(1.0).mul_add(std::f32::consts::FRAC_PI_2, 0.0).cos().powi(2);
        let sizes: Vec<f32> = base.iter().map(|c| cell * wave(*c)).collect();
        // The point under the pointer stays under the pointer.
        let m = self.last.clamp(bx, at);
        let before: f32 = (0..keys.len()).map(|i| ((m - (base[i] - cell / 2.0)) / cell).clamp(0.0, 1.0) * sizes[i] + if base[i] - cell / 2.0 <= m { gap(i) } else { 0.0 }).sum();
        let x0 = full.cx() + ui.spring(ui::id("x0"), m - before - full.cx(), if k > 0.0 { 0.05 } else { 0.3 }, 1.0);
        let len = ui.spring(ui::id("len"), sizes.iter().sum::<f32>() + 15.0, if k > 0.0 { 0.05 } else { 0.3 }, 1.0);

        // Material.
        let floor = full.h - self.margin();
        let thick = self.size + 2.0 * AIR + 6.0;
        self.panel = rect(x0 - AIR, floor - thick, len + 2.0 * AIR, thick);
        let p = self.panel;
        let ink = if self.style.velvet {
            // It rises out of the edge of the screen.
            ui.c.flip(full.h);
            ui.c.shape(&crate::island::outline(&[(p.x, p.right(), p.h, 22.0)], 16.0), 0.0, self.style.base);
            ui.c.pop();
            self.style.base.ink()
        } else {
            ui.c.shadow(p, thick * 0.34, 22.0, 6.0, Color::BLACK.a(0.22));
            ui.c.glass(p, thick * 0.34, &self.style.glass(self.style.solid, 60.0))
        };
        let top = if k > 0.01 { p.y - self.size * 0.5 - 40.0 } else { p.y };
        ui.shapes.push((rect(p.x - 18.0, top - 8.0, p.w + 36.0, full.h - top + 8.0), 0.0));
        let ground = ui.area(ui::id("floor"), p);
        if ground.right && let Some((x, y)) = ui.mouse {
            acts.push(Act::BarMenu(x, y));
        }

        self.places.clear();
        let base_y = floor - AIR - 6.0;
        let mut x = x0;
        let mut lifted = None;
        for (i, key) in keys.iter().enumerate() {
            if gap(i) > 0.0 {
                ui.c.fill(rect(x + 7.0, p.y + thick * 0.24, 1.0, thick * 0.52), 0.5, ink.fade(0.22));
                x += gap(i);
            }
            let s = sizes[i] - 10.0;
            let id = ui::id(("dock", key));
            let cx = ui.spring(ui::id((id, "x")), x + sizes[i] / 2.0 - x0, if self.drag.is_some() { 0.3 } else { 0.04 }, 0.9) + x0;
            x += sizes[i];
            let mut r = rect(cx - s / 2.0, base_y - s, s, s);
            let moving = self.drag.as_ref().is_some_and(|d| d.0 == *key);
            if moving && let (Some((_, grab)), Some((mx, _))) = (&self.drag, ui.mouse) {
                r.x = mx - grab;
            }
            self.places.push((key.clone(), rect(cx - sizes[i] / 2.0, r.y, sizes[i], floor - r.y)));
            let (a, h, b) = ui.pressable(id, rect(r.x - 5.0, r.y, r.w + 10.0, floor - r.y));
            ui.hand = false;
            let press = (1.0 - b.w / (r.w + 10.0).max(1.0)).clamp(0.0, 0.2);
            let mut ib = r.center(r.w * (1.0 - press), r.h * (1.0 - press));
            let name = match key.as_str() {
                "launcher" => {
                    launcher_icon(ui, ib.inset(ib.w * 0.06), self.style);
                    "Aplicaciones".to_string()
                }
                "trash" => {
                    trash_icon(ui, ib.inset(ib.w * 0.1), self.trash_full, ink);
                    "Papelera".into()
                }
                _ => {
                    let Some(it) = self.items.iter().find(|i| i.key == *key).cloned() else { continue };
                    let born = ui.spring_from(ui::id((id, "born")), 0.3, 1.0, 0.36, 0.72);
                    if let Some(i) = self.waiting.iter().position(|w| w.0 == *key) {
                        let t = ui.time - self.waiting[i].1;
                        if !it.windows.is_empty() || t > 5.0 {
                            self.waiting.remove(i);
                        } else {
                            ib = ib.shift(0.0, -((t * 1.6).fract() * std::f64::consts::PI).sin() as f32 * self.size * 0.4);
                            ui.animate();
                        }
                    }
                    let b = ib.center(ib.w * born, ib.h * born);
                    match apps::icon(&it.icon).or_else(|| it.windows.first().and_then(|w| apps::window_icon(HWND(w.hwnd as _)))) {
                        Some(img) => ui.c.image(&img, b, born.min(1.0)),
                        None => bar::letter(ui, b, &it.name, ink),
                    }
                    let open = ui.on(ui::id((id, "open")), !it.windows.is_empty());
                    let active = ui.on(ui::id((id, "on")), it.active);
                    let w = 4.0 + 9.0 * active;
                    ui.c.fill(rect(cx - w / 2.0, floor - 7.5, w, 4.0), 2.0, ink.fade(0.6).mix(self.style.accent, active * self.style.velvet as u8 as f32).fade(open));
                    if a.clicked && self.drag.is_none() {
                        if it.windows.is_empty() {
                            self.waiting.push((key.clone(), ui.time));
                            ui.animate();
                        }
                        acts.push(Act::Open(key.clone()));
                    }
                    if a.middle {
                        acts.push(Act::NewWindow(key.clone()));
                    }
                    if a.held && self.drag.is_none() && let Some((mx, _)) = ui.mouse && (mx - ui.press.0).abs() > 8.0 {
                        self.drag = Some((key.clone(), ui.press.0 - r.x));
                    }
                    if moving {
                        lifted = Some(a.held);
                    }
                    it.name
                }
            };
            if a.clicked && key == "launcher" {
                acts.push(Act::Start);
            }
            if a.clicked && key == "trash" {
                acts.push(Act::Open(key.clone()));
            }
            if a.right && key != "launcher" {
                acts.push(Act::Menu(key.clone()));
            }
            // Its name, over it.
            let show = ui.on(ui::id((id, "name")), a.hover && self.drag.is_none() && !popup::is_open("menu"));
            let _ = h;
            if show > 0.02 {
                let f = Font::ui(12.5).weight(550);
                let w = ui.c.measure(&name, &f, 260.0).0 + 24.0;
                let l = rect(cx - w / 2.0, r.y - 38.0 + 6.0 * (1.0 - show), w, 28.0);
                ui.c.layer(None, show);
                let ink = match self.style.skin() {
                    Skin::Solid(c) => {
                        ui.c.fill(l, 9.0, c);
                        c.ink()
                    }
                    Skin::Glass(_) => ui.c.glass(l, 10.0, &self.style.glass(0.85, 44.0)),
                };
                ui.c.text(&name, l, &f, ink, Align::Center, VAlign::Middle);
                ui.c.unlayer();
            }
        }
        match lifted {
            Some(false) => {
                if let (Some((k, _)), Some(to)) = (self.drag.take(), drop_at) {
                    acts.push(Act::Reorder(k, to));
                }
                ui.animate();
            }
            None => self.drag = None,
            _ => {}
        }
        acts
    }
}

/// Nine small tiles on a rounded plate.
fn launcher_icon(ui: &Ui, r: Rect, s: Style) {
    let (a, b) = if s.dark { (Color::hex(0x3A3C45), Color::hex(0x23242A)) } else { (Color::WHITE, Color::hex(0xDDE1E8)) };
    ui.c.fill(r, r.w * 0.24, velvet_gfx::canvas::Paint::down(r, a, b));
    const COLORS: [u32; 9] = [0xFF6A45, 0xFFB340, 0xFFD84D, 0x5ED39A, 0x4FC3F7, 0x6A8DFF, 0xB38BFF, 0xFF8FB3, 0x9AA3B2];
    let t = r.w * 0.17;
    for (i, c) in COLORS.into_iter().enumerate() {
        let at = |n: usize| 0.5 + (n as f32 - 1.0) * 0.255;
        let (cx, cy) = (r.x + r.w * at(i % 3), r.y + r.h * at(i / 3));
        ui.c.fill(rect(cx - t / 2.0, cy - t / 2.0, t, t), t * 0.3, Color::hex(c));
    }
}

/// A bin of frosted glass; with paper inside when it holds something.
fn trash_icon(ui: &mut Ui, r: Rect, full: bool, ink: Color) {
    let c = |x: f32, y: f32| (r.x + r.w * x / 100.0, r.y + r.h * y / 100.0);
    let (light, line) = (Color::WHITE, ink.mix(Color::hex(0x8A93A3), 0.5));
    if full {
        for (x, y, k, tone) in [(37.0, 21.0, 14.0, 0.96), (58.0, 17.0, 16.0, 1.0), (70.0, 25.0, 11.0, 0.9)] {
            let (x, y) = c(x, y);
            ui.c.circle(x, y, r.w * k / 100.0, Color::WHITE.mix(Color::hex(0xB9C1CE), 1.0 - tone));
        }
    }
    let (a, b, d, e) = (c(17.0, 26.0), c(83.0, 26.0), c(74.0, 95.0), c(26.0, 95.0));
    let k = r.w * 0.08;
    let body = format!("M{} {}L{} {}L{} {}Q{} {} {} {}L{} {}Q{} {} {} {}Z", a.0, a.1, b.0, b.1, d.0 + 0.6, d.1 - k, d.0, d.1, d.0 - k, d.1, e.0 + k, e.1, e.0, e.1, e.0 - 0.6, e.1 - k);
    ui.c.shape(&body, 0.0, velvet_gfx::canvas::Paint::across(r, light.a(0.72), Color::hex(0xC9D2DF).a(0.62)));
    for x in [36.0, 50.0, 64.0] {
        let (p, q) = (c(x, 36.0), c(50.0 + (x - 50.0) * 0.8, 86.0));
        ui.c.line(p.0, p.1, q.0, q.1, r.w * 0.022, line.a(0.5));
    }
    let lid = c(13.0, 22.0);
    ui.c.fill(rect(lid.0, lid.1, r.w * 0.74, r.h * 0.075), r.h * 0.037, velvet_gfx::canvas::Paint::across(r, Color::WHITE, Color::hex(0xB4BECD)));
}

// ---------- The grid of apps ----------

pub struct Grid {
    style: Style,
    pub query: TextField,
    pub page: usize,
    /// The one the keys are on.
    at: usize,
    first: bool,
    done: bool,
}

impl Grid {
    pub fn new(style: Style) -> Grid {
        Grid { style, query: TextField::default(), page: 0, at: 0, first: true, done: false }
    }

    /// True when it has to close.
    pub fn paint(&mut self, ui: &mut Ui) -> bool {
        let full = ui.c.bounds();
        let (cols, rows) = (((full.w - 160.0) / 172.0).floor().clamp(4.0, 8.0) as usize, ((full.h - 230.0) / 142.0).floor().clamp(2.0, 6.0) as usize);
        let per = cols * rows;
        // The wallpaper, out of focus.
        let g = self.style.glass(0.35 + 0.5 * self.style.solid, 300.0);
        let text = ui.c.glass(full.inset(-60.0), 0.0, &GlassStyle { refraction: 0.0, rim: 0.0, specular: 0.0, ..g });
        let ink = Ink::new(text, self.style.accent);
        let ground = ui.area(ui::id("ground"), full);

        let f = rect(full.cx() - 150.0, 46.0, 300.0, 38.0);
        ui.c.fill(f, 12.0, ink.text.fade(0.12));
        ui.c.icon("\u{E721}", rect(f.x + 10.0, f.y, 24.0, f.h), 14.0, ink.soft());
        let id = ui::id("search");
        if std::mem::take(&mut self.first) {
            ui.take_focus(id);
            find::refresh_files();
        }
        let e = ui.field(id, rect(f.x + 38.0, f.y, f.w - 48.0, f.h), &mut self.query, "Buscar", &Font::ui(14.0), ink);
        if e.changed {
            (self.page, self.at) = (0, 0);
        }

        let all = apps::all();
        let q = find::plain(self.query.text.trim());
        let mut list: Vec<(u32, &apps::App)> = all.iter().map(|a| (if q.is_empty() { 1 } else { find::score(&find::plain(&a.name), &q) }, a)).filter(|a| a.0 > 0).collect();
        if !q.is_empty() {
            list.sort_by(|a, b| b.0.cmp(&a.0));
        }
        let pages = list.len().div_ceil(per).max(1);
        // Moving with the keys, the wheel or the marks below.
        let last = list.len().saturating_sub(1);
        for (k, by) in [(VK_LEFT, -1i32), (VK_RIGHT, 1), (VK_UP, -(cols as i32)), (VK_DOWN, cols as i32), (VK_NEXT, per as i32), (VK_PRIOR, -(per as i32))] {
            if ui.key(k.0) && (q.is_empty() || !matches!(k, VK_LEFT | VK_RIGHT)) {
                self.at = (self.at as i32 + by).clamp(0, last as i32) as usize;
                self.page = self.at / per;
            }
        }
        if ui.wheel.abs() > 0.4 {
            self.page = if ui.wheel < 0.0 { (self.page + 1).min(pages - 1) } else { self.page.saturating_sub(1) };
            self.at = self.page * per;
        }
        self.page = self.page.min(pages - 1);
        let shown = ui.spring(ui::id("page"), self.page as f32, 0.42, 0.9);
        let (cw, ch) = ((full.w - 160.0) / cols as f32, (full.h - 220.0) / rows as f32);
        let icon = 72.0f32.min(ch * 0.55);
        let mut go = None;
        for (i, (_, a)) in list.iter().enumerate() {
            let p = (i / per) as f32 - shown;
            if p.abs() >= 1.0 {
                continue;
            }
            let c = rect(80.0 + (i % per % cols) as f32 * cw + p * full.w, 116.0 + (i % per / cols) as f32 * ch, cw, ch);
            let b = c.center(cw.min(150.0), ch.min(136.0));
            let (r, h, z) = ui.pressable(ui::id(("app", &a.id)), b);
            let on = !q.is_empty() && i == self.at || (q.is_empty() && self.at == i && self.at > 0);
            ui.c.fill(z, 22.0, ink.text.fade(0.10 * h.max(on as u8 as f32)));
            let ib = rect(z.cx() - icon / 2.0, z.y + 14.0, icon, icon);
            match apps::icon(&a.path()) {
                Some(img) => ui.c.image(&img, ib, 1.0),
                None => bar::letter(ui, ib, &a.name, ink.text),
            }
            ui.c.text(&a.name, rect(z.x + 6.0, ib.bottom() + 8.0, z.w - 12.0, 20.0), &Font::ui(13.0).weight(500), ink.text, Align::Center, VAlign::Middle);
            if r.clicked || (i == self.at && ui.key(VK_RETURN.0)) {
                go = Some(a.path());
            }
        }
        if list.is_empty() {
            ui.c.text("No hay ninguna aplicación con ese nombre", full, &Font::ui(16.0), ink.soft(), Align::Center, VAlign::Middle);
        }
        if pages > 1 {
            let x0 = full.cx() - pages as f32 * 11.0;
            for i in 0..pages {
                let r = rect(x0 + i as f32 * 22.0, full.h - 74.0, 22.0, 22.0);
                let a = ui.area(ui::id(("dot", i)), r);
                let on = (1.0 - (shown - i as f32).abs()).max(0.0);
                ui.c.circle(r.cx(), r.cy(), 3.5 + on, ink.text.fade(0.28 + 0.62 * on));
                if a.clicked {
                    (self.page, self.at) = (i, i * per);
                }
            }
        }
        if let Some(p) = go {
            self.done = true;
            window::timer(0, false, move || apps::launch(&p));
        }
        if ground.clicked || ui.key(VK_ESCAPE.0) {
            self.done = true;
        }
        self.done
    }
}

// ---------- On the screen ----------

struct TopView {
    top: Top,
    target: isize,
}

struct DockView {
    dock: Dock,
}

struct GridView(Grid);

struct Live {
    cfg: Mod,
    style: Style,
    mon: Monitor,
    top: Option<Rc<Window>>,
    dock: Option<Rc<Window>>,
}

thread_local! {
    static LIVE: RefCell<Option<Live>> = const { RefCell::new(None) };
    static GRID: RefCell<Option<Rc<Window>>> = const { RefCell::new(None) };
    static SPACES: Cell<(usize, usize)> = const { Cell::new((1, 0)) };
    static TRASH: Cell<bool> = const { Cell::new(false) };
    static BIN: Cell<bool> = const { Cell::new(false) };
    static AWAY: Cell<bool> = const { Cell::new(false) };
}

fn at_screen(win: &Window, r: Rect) -> Rect {
    let (o, s) = (win.rect(), win.scale());
    rect(o.x + r.x * s, o.y + r.y * s, r.w * s, r.h * s)
}

impl View for TopView {
    fn paint(&mut self, ui: &mut Ui, win: &Window) {
        skin::behind(ui, win);
        let menu = popup::is_open("menu");
        if !menu {
            self.top.open = None;
        }
        // Our own panels take the focus: the name of the program behind them stays.
        if !popup::any_open() && GRID.with(|g| g.borrow().is_none()) {
            let on = tasks::items().into_iter().find(|i| i.active).and_then(|i| {
                let f = unsafe { GetForegroundWindow() }.0 as isize;
                let w = i.windows.iter().find(|w| w.hwnd == f).or(i.windows.first())?.hwnd;
                Some((i.name, w))
            });
            (self.top.app, self.target) = on.unwrap_or(("Escritorio".into(), 0));
        }
        self.top.status = Status::now(false);
        self.top.spaces = SPACES.get();
        let hits = self.top.paint(ui);
        let c = world::clock();
        ui.after(60.0 - c.second as f32 - c.ms as f32 / 1000.0 + 0.02);
        let place = |r: Rect| Place { anchor: at_screen(win, r), edge: 1, gap: 8.0 };
        bar::set_places(self.top.places.iter().filter(|p| p.0 == "quick").map(|(n, r)| (n.clone(), place(*r))).collect());
        for (key, r) in hits {
            let (place, target, app) = (place(r), self.target, self.top.app.clone());
            if is_menu(&key) {
                self.top.open = Some(key.clone());
            }
            window::timer(0, false, move || press(&key, place, target, &app));
        }
    }

    fn message(&mut self, _: &Window, msg: u32, _: WPARAM, _: LPARAM) -> Option<isize> {
        (msg == taskbar::CALLBACK).then_some(0)
    }

    fn close(&mut self, _: &Window) -> bool {
        false
    }
}

fn press(key: &str, place: Place, target: isize, app: &str) {
    let skin = LIVE.with(|l| l.borrow().as_ref().map(|l| l.style.skin()));
    let Some(skin) = skin else { return };
    match key {
        "quick" => crate::control::toggle(place),
        "network" => crate::control::section(place, "network", 0),
        "volume" => crate::control::section(place, "volume", 1),
        "battery" => crate::control::section(place, "battery", 4),
        "windows" => views::overview(),
        "search" => search(),
        "hidden" => taskbar::open_hidden_icons(),
        "clock" => views::today(place),
        k if is_menu(k) => {
            // The menu opens from the left end of its name.
            let mut v = entries(k, app, target);
            if k == "app" && target == 0 {
                v = vec![Entry::item("", "Mostrar el escritorio", || tasks::press(&[VK_LWIN, VK_D]))];
            }
            popup::menu(place, skin, v);
        }
        k => {
            let Some(to) = k.strip_prefix("space:") else { return };
            let (n, now) = SPACES.get();
            match to.parse::<usize>() {
                Err(_) => tasks::press(&[VK_CONTROL, VK_LWIN, VK_D]),
                Ok(to) => {
                    let to = to.min(n - 1);
                    std::thread::spawn(move || {
                        for _ in 0..to.abs_diff(now) {
                            tasks::press(&[VK_CONTROL, VK_LWIN, if to > now { VK_RIGHT } else { VK_LEFT }]);
                            std::thread::sleep(std::time::Duration::from_millis(140));
                        }
                    });
                }
            }
        }
    }
}

impl View for DockView {
    fn paint(&mut self, ui: &mut Ui, win: &Window) {
        skin::behind(ui, win);
        self.dock.items = tasks::items();
        self.dock.trash_full = TRASH.get();
        for a in self.dock.paint(ui) {
            let key = match &a {
                Act::Open(k) | Act::NewWindow(k) | Act::Menu(k) => k.clone(),
                _ => String::new(),
            };
            let r = match &a {
                Act::BarMenu(x, y) => rect(*x, *y, 1.0, 1.0),
                _ => self.dock.places.iter().find(|p| p.0 == key).map(|p| p.1).unwrap_or_default(),
            };
            let place = Place { anchor: at_screen(win, r), edge: 3, gap: 12.0 };
            let skin = self.dock.style.skin();
            let item = self.dock.items.iter().find(|i| i.key == key).cloned();
            window::timer(0, false, move || match (&a, key.as_str()) {
                (Act::Open(_), "trash") => crate::open("shell:RecycleBinFolder"),
                (Act::Menu(_), "trash") => popup::menu(
                    place,
                    skin,
                    vec![Entry::item("\u{E838}", "Abrir", || crate::open("shell:RecycleBinFolder")), Entry::item("\u{E74D}", "Vaciar la papelera", empty_trash)],
                ),
                (Act::Start, _) => crate::start::toggle(),
                (Act::BarMenu(..), _) => popup::menu(place, skin, vec![Entry::item("\u{E9D9}", "Administrador de tareas", || crate::open("taskmgr.exe")), Entry::item("\u{E713}", "Configurar el escritorio", || {
                    let id = chosen(&velvet_core::mods::load()).map_or(String::new(), |m| m.id.clone());
                    crate::open_app(&format!("mods/{id}"))
                })]),
                _ => bar::act(&a, item.clone(), place, skin),
            });
        }
    }

    fn message(&mut self, _: &Window, msg: u32, _: WPARAM, _: LPARAM) -> Option<isize> {
        (msg == taskbar::CALLBACK).then_some(0)
    }

    fn close(&mut self, _: &Window) -> bool {
        false
    }
}

impl View for GridView {
    fn paint(&mut self, ui: &mut Ui, win: &Window) {
        skin::behind(ui, win);
        if self.0.paint(ui) {
            window::timer(0, false, close_grid);
        }
    }

    fn message(&mut self, win: &Window, msg: u32, w: WPARAM, _: LPARAM) -> Option<isize> {
        if msg == WM_ACTIVATE && (w.0 & 0xFFFF) as u32 == WA_INACTIVE && win.is_shown() {
            window::timer(0, false, close_grid);
        }
        None
    }
}

fn close_grid() {
    if let Some(w) = GRID.with(|g| g.borrow_mut().take()) {
        w.leave((0.0, 0.0), 1.05, 0.16);
    }
}

/// The apps of the desktop that is on. False when none is: then the start menu of the mod opens.
pub fn launch() -> bool {
    let Some((style, mon)) = LIVE.with(|l| l.borrow().as_ref().map(|l| (l.style, l.mon.clone()))) else { return false };
    if style.velvet {
        let m = Mod { selected_theme: Some("Liquid Glass".into()), ..Default::default() };
        let anchor = rect(mon.work.cx(), mon.work.bottom(), 1.0, 1.0);
        popup::toggle("start", Place { anchor, edge: 3, gap: 12.0 }, style.skin(), Box::new(Start::new(&m)));
        return true;
    }
    if GRID.with(|g| g.borrow().is_some()) {
        close_grid();
        return true;
    }
    popup::close_all();
    cover("Aplicaciones", &mon, 1.06, Box::new(GridView(Grid::new(style))));
    true
}

/// Something that takes the whole screen for a moment.
fn cover(title: &str, mon: &Monitor, from: f32, view: Box<dyn View>) {
    let kind = Kind::Overlay { topmost: true, activate: true, click_through: false };
    match Window::new(&crate::gpu(), title, kind, mon.rect, view) {
        Ok(win) => {
            tasks::let_others_come_forward();
            win.show(true);
            win.enter((0.0, 0.0), from, 0.22);
            GRID.with(|g| *g.borrow_mut() = Some(win));
        }
        Err(e) => crate::log(&format!("{title}: {e}")),
    }
}

pub fn redraw_cover() {
    GRID.with(|g| g.borrow().iter().for_each(|w| w.redraw()));
}

/// Alt+Space: a field in the upper third, with the answers under it.
pub fn search() {
    let Some((style, mon)) = LIVE.with(|l| l.borrow().as_ref().map(|l| (l.style, l.mon.clone()))) else { return };
    let m = Mod { selected_theme: Some("Solo búsqueda".into()), ..Default::default() };
    let anchor = rect(mon.rect.cx(), mon.rect.y + mon.rect.h * 0.2, 1.0, 1.0);
    popup::toggle("search", Place { anchor, edge: 1, gap: 0.0 }, style.skin(), Box::new(Start::new(&m)));
}

/// The look of the one that is on.
pub fn style() -> Option<Style> {
    LIVE.with(|l| l.borrow().as_ref().map(|l| l.style))
}

/// Whether one of the two is on.
pub fn is_on() -> bool {
    LIVE.with(|l| l.borrow().is_some())
}

/// The one the person has on, if any.
pub fn chosen(all: &[Mod]) -> Option<&Mod> {
    all.iter().find(|m| m.is_enabled && (m.id == mods::GLASSOS || m.id == mods::DESKTOP))
}

fn apply() {
    let all = mods::load();
    let want = chosen(&all).cloned();
    if LIVE.with(|l| l.borrow().as_ref().map(|l| l.cfg.clone())) == want {
        return;
    }
    close_windows();
    let Some(m) = want else {
        if !bar::is_on() {
            taskbar::show();
        }
        return restore();
    };
    let Some(mon) = monitors::all().into_iter().find(|m| m.primary) else { return };
    let style = Style::of(&m);
    taskbar::hide();
    let kind = Kind::Overlay { topmost: true, activate: false, click_through: false };
    let live = !crate::desk::DETACHED.load(Relaxed);
    let show = |w: &Rc<Window>| {
        if live {
            w.show(false);
        } else {
            w.render();
        }
    };
    let s = mon.rect;
    let top = (m.show_top_bar != Some(false)).then(|| {
        let top = Top::new(style);
        let h = (top.height() * mon.scale).round();
        let win = Window::new(&crate::gpu(), "Barra superior de Velvet", kind, rect(s.x, s.y, s.w, h), Box::new(TopView { top, target: 0 })).ok()?;
        taskbar::reserve(win.hwnd, s, 1, h);
        win.set_rect(rect(s.x, s.y, s.w, h));
        show(&win);
        Some(win)
    });
    let dock = Dock::new(&m);
    let (h, thick) = ((dock.height() * mon.scale).round(), (dock.thickness() * mon.scale).round());
    let home = rect(s.x, s.bottom() - h, s.w, h);
    let dock = Window::new(&crate::gpu(), "Dock de Velvet", kind, home, Box::new(DockView { dock })).ok();
    if let Some(w) = &dock {
        if !m.autohide {
            taskbar::reserve(w.hwnd, s, 3, thick);
            w.set_rect(home);
        }
        show(w);
    }
    LIVE.with(|l| *l.borrow_mut() = Some(Live { cfg: m.clone(), style, mon, top: top.flatten(), dock }));
    AWAY.set(false);
    watch();
    if live {
        dress(&m, style);
    }
}

fn close_windows() {
    close_grid();
    if let Some(l) = LIVE.with(|l| l.borrow_mut().take()) {
        for w in [l.top, l.dock].into_iter().flatten() {
            taskbar::release(w.hwnd);
            w.destroy();
        }
        bar::set_places(vec![]);
    }
}

pub fn start() {
    apply();
    if !is_on() {
        restore();
    }
    world::on(Topic::Config, apply);
    for t in [Topic::Windows, Topic::Volume, Topic::Status] {
        world::on(t, redraw);
    }
    world::on(Topic::Windows, full_screen);
    if let Some(w) = crate::walls::get() {
        w.on_backdrop(redraw);
    }
}

/// On the way out: Windows gets its look back, but the mod stays chosen.
pub fn stop() {
    close_windows();
    restore();
}

fn redraw() {
    LIVE.with(|l| {
        if let Some(l) = &*l.borrow() {
            [&l.top, &l.dock].into_iter().flatten().for_each(|w| w.redraw());
        }
    });
}

fn full_screen() {
    let full = tasks::fullscreen();
    let v = LIVE.with(|l| l.borrow().as_ref().map(|l| (l.mon.handle, l.top.clone(), l.dock.clone())));
    let Some((m, top, dock)) = v else { return };
    for w in [top, dock].into_iter().flatten() {
        if (full == Some(m)) == w.is_shown() {
            if w.is_shown() { w.hide() } else { w.show(false) }
        }
    }
}

/// Slides the dock away until the pointer touches the edge.
fn auto_hide() {
    let v = LIVE.with(|l| l.borrow().as_ref().filter(|l| l.cfg.autohide).and_then(|l| Some((l.dock.clone()?, l.mon.clone()))));
    let Some((win, m)) = v else { return };
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    let (x, y, away) = (p.x as f32, p.y as f32, AWAY.get());
    let thick = win.with_view(|v| unsafe { &*(v as *mut dyn View as *const DockView) }.dock.thickness()).unwrap_or(80.0) * m.scale;
    let near = if away { rect(m.rect.x, m.rect.bottom() - 2.0, m.rect.w, 2.0).contains(x, y) } else { y > m.rect.bottom() - thick * 1.3 || popup::any_open() };
    if near == away {
        AWAY.set(!near);
        win.slide(if near { (0.0, 0.0) } else { (0.0, thick) }, 0.26);
        win.let_through(!near);
    }
}

// ---------- Windows' desktops and the bin ----------

const SPACES_KEY: windows_core::PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\VirtualDesktops");

fn read_spaces() -> (usize, usize) {
    let get = |name| {
        let mut b = vec![0u8; 16 * 64];
        let mut n = b.len() as u32;
        unsafe { RegGetValueW(HKEY_CURRENT_USER, SPACES_KEY, name, RRF_RT_REG_BINARY, None, Some(b.as_mut_ptr() as _), Some(&mut n)) }.ok().ok()?;
        b.truncate(n as usize);
        Some(b)
    };
    let (Some(ids), Some(now)) = (get(w!("VirtualDesktopIDs")), get(w!("CurrentVirtualDesktop"))) else { return (1, 0) };
    let n = (ids.len() / 16).max(1);
    (n, ids.chunks(16).position(|c| c == now).unwrap_or(0))
}

/// Follows both, each at its own pace, while a desktop is on.
fn watch() {
    static ON: AtomicBool = AtomicBool::new(false);
    SPACES.set(read_spaces());
    if ON.swap(true, Relaxed) {
        return;
    }
    crate::sys::spawn(|| unsafe {
        let mut k = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, SPACES_KEY, None, KEY_NOTIFY | KEY_READ, &mut k).is_err() {
            return;
        }
        // Sleeps until something changes there.
        while RegNotifyChangeKeyValue(k, false, REG_NOTIFY_CHANGE_LAST_SET, None, false).is_ok() {
            let s = read_spaces();
            post(move || {
                if SPACES.replace(s) != s {
                    redraw();
                }
            });
        }
    });
    look_at_trash();
    window::timer(20_000, true, || {
        if is_on() || BIN.get() {
            look_at_trash();
        }
    });
    window::timer(120, true, auto_hide);
}

/// A widget shows the bin.
pub fn watch_bin(on: bool) {
    if !BIN.replace(on) && on {
        look_at_trash();
    }
}

fn look_at_trash() {
    crate::sys::spawn(|| {
        let mut i = SHQUERYRBINFO { cbSize: size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
        let full = unsafe { SHQueryRecycleBinW(None, &mut i) }.is_ok() && i.i64NumItems > 0;
        post(move || {
            if TRASH.replace(full) != full {
                world::update(Topic::Status, |d| d.pc.bin_full = full);
                crate::widgets::bin_changed();
                redraw();
            }
        });
    });
}

/// Windows asks before doing it.
fn empty_trash() {
    crate::sys::spawn(|| {
        let _ = unsafe { SHEmptyRecycleBinW(None, None, 0) };
        post(look_at_trash);
    });
}

// ---------- Windows' look ----------

const FILE: &str = "tahoe_restore.json";
const LOOK: windows_core::PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");

/// How things were before. Same file as 1.x.
#[derive(Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
struct Before {
    apps_use_light_theme: Option<u32>,
    system_uses_light_theme: Option<u32>,
    wallpaper_folder: Option<String>,
}

fn light(name: windows_core::PCWSTR) -> u32 {
    let (mut v, mut n) = (1u32, 4u32);
    unsafe {
        let _ = RegGetValueW(HKEY_CURRENT_USER, LOOK, name, RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as _), Some(&mut n));
    }
    v
}

/// Windows shows programs in light colours.
pub fn light_programs() -> bool {
    light(w!("AppsUseLightTheme")) != 0
}

fn set_light(apps: u32, system: u32) {
    if (light(w!("AppsUseLightTheme")), light(w!("SystemUsesLightTheme"))) == (apps, system) {
        return;
    }
    unsafe {
        for (name, v) in [(w!("AppsUseLightTheme"), apps), (w!("SystemUsesLightTheme"), system)] {
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, LOOK, name, REG_DWORD.0, Some(&v as *const _ as _), 4);
        }
        let what = HSTRING::from("ImmersiveColorSet");
        let _ = SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, WPARAM(0), LPARAM(what.as_ptr() as isize), SMTO_ABORTIFHUNG, 200, None);
    }
}

const OWN: [&str; 2] = ["scene:dunes", "scene:aurora"];

fn dress(m: &Mod, s: Style) {
    let mut b: Before = velvet_core::load(FILE);
    if m.sync_windows_theme != Some(false) {
        b.apps_use_light_theme.get_or_insert_with(|| light(w!("AppsUseLightTheme")));
        b.system_uses_light_theme.get_or_insert_with(|| light(w!("SystemUsesLightTheme")));
        set_light(!s.dark as u32, !s.dark as u32);
    } else if let Some(a) = b.apps_use_light_theme.take() {
        set_light(a, b.system_uses_light_theme.take().unwrap_or(1));
    }
    if let Some(w) = crate::walls::get() {
        let now = w.current().first().map(|c| c.1.clone()).unwrap_or_default();
        if !s.velvet && m.apply_theme_wallpaper != Some(false) {
            let want = OWN[s.dark as usize];
            if now != want {
                if !OWN.contains(&now.as_str()) {
                    b.wallpaper_folder = Some(now);
                }
                w.set(want, None);
            }
        } else if let Some(old) = b.wallpaper_folder.take()
            && OWN.contains(&now.as_str())
        {
            w.set(&old, None);
        }
    }
    save(&b);
}

fn save(b: &Before) {
    if *b == Before::default() {
        let _ = std::fs::remove_file(velvet_core::data_dir().join(FILE));
    } else {
        let _ = velvet_core::save(FILE, b);
    }
}

fn restore() {
    if crate::desk::DETACHED.load(Relaxed) || !velvet_core::data_dir().join(FILE).exists() {
        return;
    }
    let b: Before = velvet_core::load(FILE);
    if let Some(a) = b.apps_use_light_theme {
        set_light(a, b.system_uses_light_theme.unwrap_or(1));
    }
    if let (Some(old), Some(w)) = (&b.wallpaper_folder, crate::walls::get()) {
        // Left alone if the person chose another in the meantime.
        if w.current().first().is_some_and(|c| OWN.contains(&c.1.as_str())) {
            w.set(old, None);
        }
    }
    save(&Before::default());
}
