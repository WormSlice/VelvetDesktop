//! The window of Velvet Desktop: wallpapers, widgets, mods and settings. It draws with the same engine as the desktop and
//! talks to the program that runs there through its pipe.
pub mod drape;
pub mod gallery;
pub mod intro;
pub mod kit;
pub mod library;
pub mod mods;
pub mod preview;
pub mod settings;
pub mod store;
pub mod wall;

use kit::Look;
use serde_json::json;
use std::time::Instant;
use store::Store;
use velvet_gfx::controls::{Ink, Kind, TextField};
use velvet_gfx::window::{self, View, Window};
use velvet_gfx::{Align, Color, Font, Image, Rect, Ui, VAlign, image, rect, ui};
use wall::Wall;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Walls,
    Widgets,
    Mods,
    Themes,
    Settings,
}

const PAGES: [(Page, &str, &str); 5] = [
    (Page::Walls, "\u{E91B}", "Fondos"),
    (Page::Widgets, "\u{F0E2}", "Widgets"),
    (Page::Mods, "\u{E771}", "Mods"),
    (Page::Themes, "\u{E790}", "Temas"),
    (Page::Settings, "\u{E713}", "Ajustes"),
];

pub const SIDE: f32 = 206.0;
pub const TOP: f32 = 46.0;

/// A question, or something to write, over everything.
pub struct Dialog {
    pub title: String,
    pub text: String,
    pub field: Option<TextField>,
    pub yes: String,
    pub done: Box<dyn FnOnce(&mut App, String)>,
}

struct Toast {
    text: String,
    action: Option<(String, Box<dyn FnOnce(&mut App)>)>,
    since: Instant,
    n: u32,
}

pub struct App {
    pub store: Store,
    pub wall: Wall,
    pub page: Page,
    pub library: library::Library,
    pub gallery: gallery::Gallery,
    pub mods: mods::Mods,
    pub settings: settings::Settings,
    pub intro: Option<intro::Intro>,
    pub dialog: Option<Dialog>,
    toast: Option<Toast>,
    toasts: u32,
    logo: Option<Image>,
    active: bool,
    /// Pictures for review: nothing has to arrive from outside.
    pub alone: bool,
}

impl Default for App {
    fn default() -> App {
        App::new()
    }
}

/// Little drawings need something to show: a song, the time ahead, the network. The real ones belong to the desktop.
fn sample_world(gpu: &std::rc::Rc<velvet_gfx::Gpu>) {
    use velvet_art::scenes;
    use velvet_shell::world::{self, Topic};
    let mut d = velvet_art::Data::sample();
    d.music.cover = scenes::find("dunes").and_then(|s| scenes::Player::new(gpu, s).ok()?.still(360, 360, &d).ok());
    world::update(Topic::Config, |w| *w = d);
    velvet_shell::control::set_brightness_shown(Some(0.7));
    velvet_shell::sys::net::set_sample();
}

impl App {
    pub fn new() -> App {
        let gpu = velvet_shell::gpu();
        let store = Store::load();
        sample_world(&gpu);
        // The big picture inside the icon is a PNG at its end.
        const ICO: &[u8] = include_bytes!("../velvet.ico");
        let at = ICO.windows(4).rposition(|w| w == b"\x89PNG").unwrap_or(0);
        let logo = image::Pixels::decode(&gpu.wic, &ICO[at..], 256).and_then(|p| Image::from_pixels(&gpu, &p)).ok();
        App {
            library: library::Library::new(&store),
            gallery: Default::default(),
            mods: Default::default(),
            settings: Default::default(),
            intro: (!store.performance.welcomed).then(intro::Intro::new),
            store,
            wall: Wall::default(),
            page: Page::Walls,
            dialog: None,
            toast: None,
            toasts: 0,
            logo,
            active: true,
            alone: false,
        }
    }

    /// "mods", "widgets"... and what comes after a slash: "mods/wallpaperly.mod.taskbar.styler".
    pub fn go(&mut self, to: &str) {
        let (page, rest) = to.split_once('/').unwrap_or((to, ""));
        self.page = match page {
            "widgets" => Page::Widgets,
            "themes" => Page::Themes,
            "mods" if mods::is_theme(rest) => Page::Themes,
            "mods" | "island" => Page::Mods,
            "settings" | "updates" | "about" => Page::Settings,
            "welcome" => {
                self.intro = Some(intro::Intro::new());
                Page::Walls
            }
            _ => Page::Walls,
        };
        match page {
            "mods" => self.mods.select(rest),
            "island" => self.mods.select(mods::ISLAND),
            "updates" => self.settings.select("Actualizaciones"),
            "about" => self.settings.select("Acerca de"),
            _ => {}
        }
    }

    pub fn say(&mut self, text: impl Into<String>) {
        self.offer(text, None);
    }

    /// A message with something to do about it.
    pub fn offer(&mut self, text: impl Into<String>, action: Option<(String, Box<dyn FnOnce(&mut App)>)>) {
        self.toasts += 1;
        self.toast = Some(Toast { text: text.into(), action, since: Instant::now(), n: self.toasts });
    }

    pub fn look(&self) -> Look {
        let dark = match self.store.settings.theme {
            1 => false,
            2 => true,
            _ => !velvet_shell::desktop::light_programs(),
        };
        // Dull wallpapers still give a colour that can be told from the text.
        let (h, s, v) = self.wall.accent.unwrap_or_else(velvet_shell::skin::accent).to_hsv();
        Look::new(dark, Color::from_hsv(h, if s < 0.08 { s } else { s.max(0.52) }, v.max(0.82)))
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        for f in kit::inbox() {
            f(self);
        }
        self.store.tick(ui);
        let live = self.active && !self.store.performance.optimized && self.intro.as_ref().is_none_or(|i| i.step > 0);
        self.wall.tick(ui, &self.store.wallpaper(), &self.store.adjust, self.store.settings.scaling, live);
        let look = self.look();
        let all = ui.c.bounds();
        if let Some(mut i) = self.intro.take_if(|i| !i.is_over()) {
            i.paint(ui, self);
            self.intro = Some(i);
            return self.corner(ui, Ink::new(Color::WHITE, look.ink.accent));
        }
        self.wall.paint_sky(ui, &look);
        self.sidebar(ui, &look);
        // Each page comes in from just below.
        let at = ui::id(("page", self.page as u32));
        for (p, ..) in PAGES {
            if p != self.page {
                ui.forget(ui::id(("page", p as u32)));
            }
        }
        let t = ui.spring_from(at, 0.0, 1.0, 0.34, 1.0);
        let area = rect(SIDE, 0.0, all.w - SIDE, all.h);
        let covered = self.dialog.is_some();
        let mouse = ui.mouse;
        if covered {
            ui.mouse = None;
            ui.quiet = true;
        }
        if t < 1.0 {
            ui.c.layer(None, t);
            ui.c.translate(0.0, (1.0 - t) * 14.0);
        }
        match self.page {
            Page::Walls => library::paint(self, ui, area, &look),
            Page::Widgets => gallery::paint(self, ui, area, &look),
            Page::Mods | Page::Themes => mods::paint(self, ui, area, &look),
            Page::Settings => settings::paint(self, ui, area, &look),
        }
        if t < 1.0 {
            ui.c.pop();
            ui.c.unlayer();
        }
        ui.quiet = false;
        ui.mouse = mouse;
        self.corner(ui, look.ink);
        self.paint_toast(ui, &look);
        self.paint_dialog(ui, &look);
        if self.intro.as_mut().is_some_and(|i| i.reveal(ui)) {
            self.intro = None;
        }
    }

    fn sidebar(&mut self, ui: &mut Ui, look: &Look) {
        let ink = look.ink;
        if let Some(l) = &self.logo {
            ui.c.image(l, rect(20.0, 18.0, 34.0, 34.0), 1.0);
        }
        ui.c.text("Velvet", rect(63.0, 18.0, 120.0, 34.0), &Font::new(kit::DISPLAY, 19.0, 680), ink.text, Align::Left, VAlign::Middle);
        let y0 = 78.0;
        let at = PAGES.iter().position(|p| p.0 == self.page).unwrap_or(0) as f32;
        let y = ui.spring(ui::id("nav"), at, 0.3, 0.84);
        ui.c.fill(rect(12.0, y0 + y * 44.0, SIDE - 26.0, 40.0), 11.0, ink.text.fade(0.10));
        for (i, (p, g, name)) in PAGES.into_iter().enumerate() {
            let b = rect(12.0, y0 + i as f32 * 44.0, SIDE - 26.0, 40.0);
            let (a, h, _) = ui.pressable(ui::id(("nav", i)), b);
            let on = ui.on(ui::id(("nav on", i)), p == self.page);
            if p != self.page {
                ui.c.fill(b, 11.0, ink.text.fade(0.05 * h));
            }
            let c = ink.text.fade(0.66 + 0.34 * on.max(h * 0.5));
            ui.c.icon(g, rect(b.x + 12.0, b.y, 20.0, b.h), 17.0, c.mix(ink.accent, on));
            ui.c.text(name, rect(b.x + 44.0, b.y, 120.0, b.h), &Font::ui(14.0).weight(if on > 0.5 { 620 } else { 480 }), c, Align::Left, VAlign::Middle);
            if a.clicked {
                self.page = p;
            }
        }
        // The wallpaper, at hand from any page.
        let h = ui.c.h;
        if !self.store.running && !self.alone {
            ui.c.text("Velvet no está funcionando en el escritorio", rect(22.0, h - 132.0, SIDE - 44.0, 40.0), &Font::ui(12.0).wrap(), ink.soft(), Align::Left, VAlign::Top);
            if ui.button(ui::id("run"), rect(20.0, h - 88.0, SIDE - 42.0, 32.0), "Iniciar", "\u{E768}", Kind::Primary, ink) {
                start_desktop();
                self.store.refresh();
            }
            return;
        }
        let paused = self.store.paused;
        for (i, (g, what)) in [(if paused { "\u{E768}" } else { "\u{E769}" }, if paused { "Reanudar el fondo" } else { "Pausar el fondo" }), ("\u{E893}", "Siguiente fondo")].into_iter().enumerate() {
            let b = rect(14.0 + i as f32 * 42.0, h - 56.0, 38.0, 38.0);
            let a = ui.icon_button(ui::id(("wall", i)), b, g, 16.0, ink);
            tip(ui, ui::id(("tip", i)), b, a.hover, what, ink);
            if a.clicked && i == 0 {
                self.store.paused = !paused;
                kit::tell(json!({ "do": "pause" }));
            } else if a.clicked {
                kit::tell(json!({ "do": "next" }));
                self.store.refresh();
            }
        }
        if let Some(v) = self.settings.news() {
            let b = rect(14.0, h - 100.0, SIDE - 30.0, 34.0);
            if ui.button(ui::id("news"), b, &format!("Versión {v}"), "\u{E896}", Kind::Primary, ink) {
                self.go("updates");
            }
        }
    }

    /// Minimise, maximise and close.
    fn corner(&mut self, ui: &mut Ui, ink: Ink) {
        let zoomed = kit::window().is_some_and(|w| unsafe { IsZoomed(w.hwnd).as_bool() });
        for (i, g) in ["\u{E921}", if zoomed { "\u{E923}" } else { "\u{E922}" }, "\u{E8BB}"].into_iter().enumerate() {
            let b = rect(ui.c.w - 138.0 + i as f32 * 46.0, 0.0, 46.0, 34.0);
            let a = ui.area(ui::id(("corner", i)), b);
            let h = ui.on(ui::id(("corner h", i)), a.hover);
            ui.c.fill(b, 0.0, if i == 2 { Color::hex(0xC42B1C).a(h) } else { ink.text.fade(0.09 * h) });
            ui.c.icon(g, b, 10.0, if i == 2 { ink.text.mix(Color::WHITE, h) } else { ink.text });
            if a.clicked && let Some(w) = kit::window() {
                let h = w.hwnd.0 as isize;
                window::timer(0, false, move || unsafe {
                    let h = windows::Win32::Foundation::HWND(h as _);
                    match i {
                        2 => drop(PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0))),
                        1 => drop(ShowWindow(h, if IsZoomed(h).as_bool() { SW_RESTORE } else { SW_MAXIMIZE })),
                        _ => drop(ShowWindow(h, SW_MINIMIZE)),
                    }
                });
            }
        }
    }

    fn paint_toast(&mut self, ui: &mut Ui, look: &Look) {
        let Some(t) = &self.toast else { return };
        let lasts = if t.action.is_some() { 7.0 } else { 3.2 };
        let age = t.since.elapsed().as_secs_f32();
        let gone = age > lasts;
        let k = ui.spring_from(ui::id(("toast", t.n)), 0.0, !gone as u8 as f32, 0.32, 0.86);
        if gone && k < 0.01 {
            self.toast = None;
            return;
        }
        ui.after((lasts - age).max(0.02));
        let ink = look.ink;
        let f = Font::ui(13.5).weight(500);
        let act = t.action.as_ref().map(|a| a.0.clone());
        let more = act.as_ref().map_or(0.0, |a| ui.button_width(a, "") + 6.0);
        let w = (ui.c.measure(&t.text, &f, 700.0).0 + 40.0 + more).min(ui.c.w - SIDE - 40.0);
        let r = rect(SIDE + (ui.c.w - SIDE - w) / 2.0, ui.c.h - 66.0 + (1.0 - k) * 24.0, w, 44.0);
        ui.c.layer(None, k.clamp(0.0, 1.0));
        ui.c.shadow(r, 22.0, 22.0, 8.0, Color::BLACK.a(0.35));
        ui.c.fill(r, 22.0, look.raised());
        ui.c.stroke(r, 22.0, 1.0, ink.line());
        ui.c.text(&t.text, rect(r.x + 20.0, r.y, r.w - 30.0 - more, r.h), &f, ink.text, Align::Left, VAlign::Middle);
        let hit = act.is_some_and(|a| ui.button(ui::id("toast act"), rect(r.right() - more - 4.0, r.y + 7.0, more, 30.0), &a, "", Kind::Plain, ink));
        ui.c.unlayer();
        if hit && let Some((_, f)) = self.toast.take().and_then(|t| t.action) {
            f(self);
        }
    }

    fn paint_dialog(&mut self, ui: &mut Ui, look: &Look) {
        let Some(d) = &mut self.dialog else { return ui.forget(ui::id("dialog")) };
        let ink = look.ink;
        let t = ui.spring_from(ui::id("dialog"), 0.0, 1.0, 0.3, 0.9);
        let all = ui.c.bounds();
        ui.area(ui::id("behind the dialog"), rect(0.0, 34.0, all.w, all.h));
        ui.c.fill(all, 0.0, Color::BLACK.a(0.45 * t.min(1.0)));
        let f = Font::ui(13.5).wrap().lead(1.4);
        let words = ui.c.measure(&d.text, &f, 352.0).1;
        let h = 74.0 + words + if d.field.is_some() { 50.0 } else { 0.0 } + 66.0;
        let r = all.center(400.0, h).shift(0.0, (1.0 - t) * 18.0);
        ui.c.layer(None, t.clamp(0.0, 1.0));
        ui.c.shadow(r, 18.0, 40.0, 16.0, Color::BLACK.a(0.45));
        ui.c.fill(r, 18.0, look.raised());
        let b = r.inset(24.0);
        ui.c.text(&d.title, rect(b.x, b.y - 4.0, b.w, 30.0), &Font::new(kit::DISPLAY, 19.0, 650), ink.text, Align::Left, VAlign::Middle);
        ui.c.text(&d.text, rect(b.x, b.y + 36.0, b.w, words + 6.0), &f, ink.soft(), Align::Left, VAlign::Top);
        let mut enter = false;
        if let Some(f) = &mut d.field {
            let l = rect(b.x, b.y + 46.0 + words, b.w, 38.0);
            let id = ui::id("dialog field");
            if t < 0.05 {
                ui.take_focus(id);
            }
            ui.c.fill(l, 10.0, ink.fill());
            ui.c.stroke(l, 10.0, 1.4, ink.accent);
            enter = ui.field(id, l.pad(12.0, 0.0), f, "", &Font::ui(14.0), ink).enter;
        }
        let w = ui.button_width(&d.yes, "").max(96.0);
        let y = b.bottom() - 34.0;
        let yes = ui.button(ui::id("dialog yes"), rect(b.right() - w, y, w, 34.0), &d.yes, "", Kind::Primary, ink);
        let no = ui.button(ui::id("dialog no"), rect(b.right() - w - 104.0, y, 96.0, 34.0), "Cancelar", "", Kind::Plain, ink) || ui.key(VK_ESCAPE.0);
        ui.c.unlayer();
        if no {
            self.dialog = None;
        } else if (yes || enter) && let Some(d) = self.dialog.take() {
            (d.done)(self, d.field.map(|f| f.text).unwrap_or_default());
        }
    }
}

/// A few words under something, after a moment on it.
pub fn tip(ui: &mut Ui, id: u64, r: Rect, hover: bool, text: &str, ink: Ink) {
    let k = ui.spring(id, hover as u8 as f32, if hover { 0.5 } else { 0.16 }, 1.0);
    let k = ((k - 0.75) * 4.0).clamp(0.0, 1.0);
    if k > 0.0 {
        let w = ui.c.measure(text, &Font::ui(12.0), 300.0).0 + 18.0;
        let b = rect(r.x.min(ui.c.w - w - 6.0), r.y - 32.0, w, 26.0);
        let (back, front) = if ink.on_dark() { (Color::hex(0x2C2C32), Color::WHITE) } else { (Color::hex(0x26262B), Color::WHITE) };
        ui.c.fill(b, 8.0, back.a(k));
        ui.c.text(text, b, &Font::ui(12.0), front.a(k), Align::Center, VAlign::Middle);
    }
}

/// The program of the desktop, next to this one.
pub fn start_desktop() {
    let exe = std::env::current_exe().unwrap_or_default().with_file_name("velvet.exe");
    if exe.exists() && let Err(e) = std::process::Command::new(&exe).spawn() {
        velvet_shell::log(&format!("{}: {e}", exe.display()));
    }
}

impl View for App {
    fn paint(&mut self, ui: &mut Ui, win: &Window) {
        win.caption.set(rect(0.0, 0.0, ui.c.w, TOP));
        self.draw(ui);
    }

    fn message(&mut self, win: &Window, msg: u32, w: WPARAM, _: LPARAM) -> Option<isize> {
        match msg {
            WM_ACTIVATE => {
                self.active = (w.0 & 0xFFFF) as u32 != WA_INACTIVE;
                if self.active {
                    self.store.reload();
                    self.library.refresh(&self.store);
                }
                win.redraw();
            }
            WM_SETTINGCHANGE => win.redraw(),
            _ => {}
        }
        None
    }

    fn close(&mut self, _: &Window) -> bool {
        self.store.flush();
        // The last orders are on their way.
        window::timer(150, false, window::quit);
        true
    }
}
