//! The welcome. A camera travels close over velvet, draws back and finds the name under it; somebody pulls the sheet
//! away and the desktop is there, alive. Then it is dressed step by step, in front of the person, with the real pieces.
use crate::drape::{self, Drape, Shot};
use crate::kit::{DISPLAY, Look};
use crate::mods::widgets_of;
use crate::preview::{self, What};
use crate::store::{PERFORMANCE, SETTINGS};
use crate::{App, Page, kit};
use std::rc::Rc;
use velvet_art::{scenes, widgets as art};
use velvet_core::mods::{LOOKS, TASKBAR, TASKBAR_THEMES};
use velvet_core::settings::rule;
use velvet_core::widgets::Placed;
use velvet_gfx::controls::{Ink, Kind};
use velvet_gfx::{Align, Backdrop, Color, Font, GlassPass, Image, Paint, Rect, Ui, VAlign, rect, ui};
use velvet_shell::skin;
use velvet_shell::walls::{self, Show};
use windows::Win32::UI::Input::KeyboardAndMouse::*;

/// When the sheet starts to be pulled, and how long it takes to leave.
const TUG: f64 = 4.55;
const AWAY: f64 = 1.05;
/// What is under it, and what comes after while nobody presses anything.
const WORLDS: &[&str] = &["sakura", "aurora", "waves", "koi", "jelly", "stars"];
const EACH: f64 = 2.8;
const WALL: usize = 1;
pub const BAR: usize = 2;
const WIDGETS: usize = 3;
const PACE: usize = 4;
const END: usize = 5;

/// The wallpaper as it lies behind the glass of the little desktop.
struct Behind {
    key: (String, u32, u32),
    pic: Rc<Backdrop>,
}

pub struct Intro {
    began: Option<f64>,
    pub step: usize,
    /// When the sheet came down again, and when it hid everything.
    closed: Option<f64>,
    over: Option<f64>,
    drape: Option<Drape>,
    /// The worlds already open: the one seen and the next, with their numbers.
    worlds: Vec<(usize, Show)>,
    /// The wallpaper leaving, the place the new one grows from and since when.
    old: Option<(Image, (f32, f32), f64)>,
    behind: Option<Behind>,
    pass: Option<Rc<GlassPass>>,
    /// Chosen widgets: 0 = the ones there were, 1 = none, then the sets.
    pub set: usize,
    offered: [bool; END + 1],
    had: Option<Vec<Placed>>,
    palette: bool,
    shots: preview::Shots,
}

impl Default for Intro {
    fn default() -> Self {
        Self::new()
    }
}

/// Fast at first and soft at the end.
fn out(t: f64) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0) as f32).powi(4)
}

fn both(t: f64) -> f32 {
    let t = t.clamp(0.0, 1.0) as f32;
    t * t * (3.0 - 2.0 * t)
}

/// From rest to rest, without a jolt at either end.
fn smoother(t: f64) -> f32 {
    let t = t.clamp(0.0, 1.0) as f32;
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

impl Intro {
    pub fn new() -> Intro {
        Intro {
            began: None,
            step: 0,
            closed: None,
            over: None,
            drape: None,
            worlds: vec![],
            old: None,
            behind: None,
            pass: None,
            set: 0,
            offered: Default::default(),
            had: None,
            palette: false,
            shots: Default::default(),
        }
    }

    /// Straight to one of the steps, for the review pictures.
    pub fn at(step: usize) -> Intro {
        Intro { step, began: Some(-100.0), ..Intro::new() }
    }

    /// The app is already there; only the sheet is left in front.
    pub fn is_over(&self) -> bool {
        self.over.is_some()
    }

    pub fn finish(&mut self, ui: &Ui, app: &mut App) {
        app.store.performance.welcomed = true;
        app.store.touch(PERFORMANCE);
        self.closed.get_or_insert(ui.time);
    }

    /// The whole window.
    pub fn paint(&mut self, ui: &mut Ui, app: &mut App) {
        ui.animate();
        self.shots.frame();
        let now = ui.time;
        let t = now - *self.began.get_or_insert(now);
        if self.had.is_none() {
            self.had = Some(app.store.widgets.clone());
            self.set = app.store.widgets.is_empty() as usize;
        }
        let look = Look::new(true, app.look().ink.accent);
        ui.c.fill(ui.c.bounds(), 0.0, Color::BLACK);
        if self.drape.is_none() {
            self.drape = Drape::new(&velvet_shell::gpu(), "Velvet").inspect_err(|e| velvet_shell::log(&format!("tela: {}", e.message()))).ok();
        }
        if self.step == 0 { self.opening(ui, app, t) } else { self.steps(ui, app, &look) }
        if let Some(c) = self.closed {
            let k = ((now - c) / 0.8).min(1.0);
            self.sheet(ui, 1.0 - k as f32);
            if k >= 1.0 {
                app.page = Page::Walls;
                self.over = Some(now);
            }
        }
    }

    /// How much of the sheet has left the app in sight; nothing while the welcome has not ended.
    fn gone(&self, now: f64) -> Option<f64> {
        self.over.map(|o| ((now - o - 0.12) / AWAY).clamp(0.0, 1.0))
    }

    /// The sheet leaving the app in sight. True when nothing is left of it.
    pub fn reveal(&mut self, ui: &mut Ui) -> bool {
        ui.animate();
        // Asked for again from a page: it begins on the next frame.
        let Some(k) = self.gone(ui.time) else { return false };
        self.sheet(ui, k as f32);
        k >= 1.0
    }

    /// Plain cloth, seen from the front.
    fn sheet(&mut self, ui: &Ui, pull: f32) {
        if let Some(d) = self.drape.as_mut().filter(|_| pull < 1.0) {
            let s = Shot { centre: (0.0, 0.0), zoom: 1.0, tilt: 0.0, roll: 0.0, relief: 0.0, tense: 0.0, pull, light: 1.0, from: 0.60, high: 0.5, glint: -3.0 };
            d.paint(&ui.c, ui.time.rem_euclid(3600.0) as f32, &s);
        }
    }

    // ---------- The opening ----------

    /// What the sheet was hiding: one world after another, each opening over the last like an iris.
    fn world(&mut self, ui: &mut Ui, bare: f64, near: f32) {
        let all = ui.c.bounds();
        let gpu = velvet_shell::gpu();
        // The first stays a little longer: the name is still arriving.
        let turn = ((bare - 0.9) / EACH).max(0.0);
        let now = turn as usize;
        let k = if now == 0 { 1.0 } else { smoother(turn.fract() * EACH / 1.25) };
        self.worlds.retain(|w| w.0 >= now || (w.0 + 1 == now && k < 1.0));
        // The next one is opened while nothing moves.
        let next = if k >= 1.0 && (now > 0 || bare > AWAY) { now + 1 } else { now };
        for n in now..=next {
            if !self.worlds.iter().any(|w| w.0 == n)
                && let Some(s) = walls::resolve(&format!("scene:{}", WORLDS[n % WORLDS.len()])).and_then(|w| Show::open(&gpu, &w, (1600, 900)).ok())
            {
                self.worlds.push((n, s));
            }
        }
        self.worlds.sort_by_key(|w| w.0);
        for (n, s) in &mut self.worlds {
            s.tick((0.5, 0.5), &Default::default(), velvet_core::settings::scaler::UNIFORM_FILL);
            let Some(i) = s.image().filter(|_| bare > 0.0 && *n <= now) else { continue };
            let mine = *n == now && k < 1.0;
            let z = near * if mine { 1.10 - 0.10 * k } else { 1.0 };
            let (w, h) = (all.w * z, all.h * z);
            let r = all.w.hypot(all.h) * 0.62 * k;
            if mine {
                ui.c.layer_mask(&Paint::Radial((all.cx(), all.cy()), (r.max(1.0), r.max(1.0)), vec![(0.0, Color::WHITE), (0.86, Color::WHITE), (1.0, Color::WHITE.a(0.0))]));
            }
            ui.c.cover(i, rect(all.cx() - w / 2.0, all.cy() - h / 2.0, w, h), 0.0, 1.0);
            if mine {
                ui.c.unlayer();
                ui.c.ring(all.cx(), all.cy(), r * 0.93, 0.10 * r * (1.0 - k) + 1.0, Color::WHITE.a(0.22 * (1.0 - k)));
            }
        }
        if bare > 0.0 {
            ui.c.fill(all, 0.0, Paint::down(all, Color::BLACK.a(0.08), Color::BLACK.a(0.58)));
            let dark = Paint::Radial((all.cx(), all.cy()), (all.w * 0.46, all.h * 0.42), vec![(0.0, Color::BLACK.a(0.20)), (1.0, Color::BLACK.a(0.0))]);
            ui.c.fill(all, 0.0, dark);
        }
    }

    fn opening(&mut self, ui: &mut Ui, app: &mut App, t: f64) {
        let all = ui.c.bounds();
        let bare = t - TUG;
        // The camera is still arriving when the sheet leaves.
        let near = 1.0 + 0.16 * (1.0 - out(bare / 2.6));
        self.world(ui, bare, near);
        // The letters that were under it.
        let up = both((bare - 0.75) / 0.9);
        if bare > 0.0 {
            let b = drape::place(all);
            let b = Rect { y: b.y - 0.085 * all.h * up, ..b };
            let ink = Paint::down(rect(b.x, b.cy() - 0.13 * all.h, b.w, 0.26 * all.h), Color::WHITE, Color::hex(0xFFD9E2));
            ui.c.shadow_begin();
            ui.c.text("Velvet", b, &drape::font(all.h), Color::BLACK, Align::Center, VAlign::Middle);
            ui.c.shadow_end(0.05 * all.h, 0.018 * all.h, Color::hex(0x1A0420).a(0.55));
            ui.c.text("Velvet", b, &drape::font(all.h), ink, Align::Center, VAlign::Middle);
        }
        // Somebody in a hurry goes straight to the pull.
        let ink = Ink::new(Color::WHITE, Color::hex(0xFFF1EA));
        if t < TUG && (ui.area(ui::id("hurry"), all).clicked || ui.key(VK_RETURN.0) || ui.key(VK_SPACE.0)) {
            self.began = Some(ui.time - TUG);
        }
        if bare < AWAY
            && let Some(d) = &mut self.drape
        {
            let k = smoother(t / 3.9);
            let mix = |a: f32, b: f32| a + (b - a) * k;
            let s = Shot {
                centre: (mix(-0.47, 0.0), mix(0.06, 0.0)),
                zoom: 0.17 * (1.0f32 / 0.17).powf(k),
                tilt: mix(1.02, 0.0),
                roll: mix(-0.42, 0.0),
                relief: 1.0,
                tense: both((bare + 0.42) / 0.5),
                pull: (bare / AWAY).max(0.0) as f32,
                light: both((t - 0.05) / 1.1),
                from: mix(0.86, 0.60),
                high: mix(0.30, 0.50),
                glint: -1.3 + 2.6 * ((t - 3.3) / 1.15) as f32,
            };
            d.paint(&ui.c, ui.time.rem_euclid(3600.0) as f32, &s);
        }
        let y = all.cy() + 0.085 * all.h;
        if bare > 0.9 {
            // The rest of the name, as wide as the word above it.
            let (size, wide) = (0.047 * all.h, ui.c.measure("Velvet", &drape::font(all.h), 4000.0).0);
            let (f, rest) = (Font::new(DISPLAY, size, 560), "DESKTOP");
            let widths: Vec<f32> = rest.char_indices().map(|(i, c)| ui.c.measure(&rest[i..i + c.len_utf8()], &f, 400.0).0).collect();
            let gap = (wide * 0.965 - widths.iter().sum::<f32>()) / (rest.len() - 1) as f32;
            let mut x = all.cx() - wide * 0.965 / 2.0;
            for (i, w) in widths.iter().enumerate() {
                let k = out((bare - 0.95 - i as f64 * 0.06) / 0.8);
                ui.c.text(&rest[i..=i], rect(x, y - 0.012 * all.h + 14.0 * (1.0 - k), w + 4.0, size * 1.4), &f, Color::WHITE.a(k), Align::Left, VAlign::Middle);
                x += w + gap;
            }
        }
        let late = out((bare - 1.75) / 0.8);
        if late > 0.0 {
            ui.c.layer(None, late);
            let y = y + 16.0 * (1.0 - late);
            let (line, place) = ("Fondos vivos, widgets y una barra a tu gusto", rect(0.0, y + 0.078 * all.h, all.w, 40.0));
            let f = Font::new(DISPLAY, 0.030 * all.h, 560);
            for deep in [0.03, 0.008] {
                ui.c.shadow_begin();
                ui.c.text(line, place, &f, Color::BLACK, Align::Center, VAlign::Middle);
                ui.c.shadow_end(deep * all.h, 0.0, Color::hex(0x120318).a(0.75));
            }
            ui.c.text(line, place, &f, Color::WHITE, Align::Center, VAlign::Middle);
            let b = rect(all.cx() - 92.0, all.h - 118.0, 184.0, 50.0);
            if ui.button(ui::id("begin"), b, "Empezar", "", Kind::Primary, ink) || ui.key(VK_RETURN.0) {
                self.step = WALL;
                // The person's own wallpaper grows out of the button.
                self.old = self.worlds.iter().find_map(|w| w.1.image().cloned()).map(|i| (i, (b.cx(), b.cy()), ui.time));
                self.worlds.clear();
            }
            ui.c.unlayer();
        }
        let skip = both((t - 1.0) / 0.6);
        ui.c.layer(None, 0.75 * skip);
        if self.closed.is_none() && (ui.button(ui::id("skip"), rect(24.0, all.h - 58.0, 92.0, 36.0), "Saltar", "", Kind::Ghost, ink) || ui.key(VK_ESCAPE.0)) {
            self.finish(ui, app);
        }
        ui.c.unlayer();
    }

    // ---------- The steps ----------

    fn steps(&mut self, ui: &mut Ui, app: &mut App, look: &Look) {
        let all = ui.c.bounds();
        let ink = look.ink;
        app.wall.paint_sky(ui, look);
        // The little desktop: over the whole window at the ends, on a stand between them.
        let near = ui.spring(ui::id("near"), matches!(self.step, WALL | END) as u8 as f32, 0.62, 0.9);
        let h = all.h - 46.0 - 246.0;
        let w = (h * 16.0 / 9.0).min(all.w - 80.0);
        let small = rect(all.cx() - w / 2.0, 46.0 + (h - w * 9.0 / 16.0) / 2.0, w, w * 9.0 / 16.0);
        let k = (all.w / 16.0).max(all.h / 9.0);
        let big = rect(all.cx() - k * 8.0, all.cy() - k * 4.5, k * 16.0, k * 9.0);
        let mix = |a: f32, b: f32| a + (b - a) * near;
        let m = rect(mix(small.x, big.x), mix(small.y, big.y), mix(small.w, big.w), mix(small.h, big.h));
        self.desktop(ui, app, m, 16.0 * (1.0 - near).clamp(0.0, 1.0));

        let t = ui.spring_from(ui::id(("step", self.step)), 0.0, 1.0, 0.55, 1.0);
        for i in 1..=END {
            if i != self.step {
                ui.forget(ui::id(("step", i)));
            }
        }
        ui.c.layer(None, t);
        ui.c.translate(0.0, 26.0 * (1.0 - t));
        let area = rect(40.0, all.h - 238.0, all.w - 80.0, 160.0);
        match self.step {
            WALL => self.choose_wall(ui, app, look),
            BAR => self.choose_bar(ui, app, area, look),
            WIDGETS => self.choose_widgets(ui, app, area, look),
            PACE => self.choose_pace(ui, app, area, look),
            _ => self.farewell(ui, look),
        }
        ui.c.pop();
        ui.c.unlayer();

        // How far it is, and the way on.
        let y = all.h - 56.0;
        for i in 0..5 {
            let on = ui.on(ui::id(("mark", i)), self.step > i);
            ui.c.fill(rect(40.0 + i as f32 * 42.0, y + 18.0, 34.0, 3.0), 1.5, Color::WHITE.a(0.22).mix(ink.accent, on));
        }
        let last = self.step == END;
        let go = ui.button(ui::id("next"), rect(all.w - 40.0 - 150.0, y, 150.0, 40.0), if last { "Entrar" } else { "Siguiente" }, "", Kind::Primary, ink);
        if (go || ui.key(VK_RETURN.0)) && self.closed.is_none() {
            if last {
                self.finish(ui, app);
            } else {
                self.step += 1;
                self.offer(app);
            }
        }
        if self.step > WALL && ui.button(ui::id("back"), rect(all.w - 40.0 - 150.0 - 108.0, y, 98.0, 40.0), "Atrás", "", Kind::Ghost, Ink::new(Color::WHITE, ink.accent)) {
            self.step -= 1;
        }
    }

    /// Who has just installed it sees each piece already on, and takes it off if they want.
    fn offer(&mut self, app: &mut App) {
        if app.store.performance.welcomed || std::mem::replace(&mut self.offered[self.step], true) {
            return;
        }
        if self.step == BAR && !app.store.of(TASKBAR).is_enabled {
            app.store.change(TASKBAR, |m| (m.is_enabled, m.selected_theme) = (true, Some("Cristal".into())));
        }
        if self.step == WIDGETS && self.set == 1 {
            self.set = 2;
            app.store.set_widgets(self.chosen(2));
        }
    }

    /// The wallpaper with the bar and the widgets chosen so far, inside `m`.
    fn desktop(&mut self, ui: &mut Ui, app: &mut App, m: Rect, radius: f32) {
        let Some(img) = app.wall.image().cloned() else { return };
        let small = radius / 16.0;
        if small > 0.01 {
            ui.c.shadow(m, radius, 46.0, 18.0, Color::BLACK.a(0.55 * small));
        }
        ui.c.layer_round(m, radius, 1.0);
        let now = ui.time;
        // The new wallpaper grows from where it was picked.
        let grow = self.old.as_ref().map_or(1.0, |o| both((now - o.2) / 0.95));
        match &self.old {
            Some((old, at, _)) if grow < 1.0 => {
                ui.c.image(old, m, 1.0);
                let r = (m.w.hypot(m.h)) * grow;
                let c = rect(at.0 - r, at.1 - r, 2.0 * r, 2.0 * r);
                ui.c.layer_round(c, r, 1.0);
                ui.c.image(&img, m, 1.0);
                ui.c.unlayer();
                ui.c.ring(at.0, at.1, r, 5.0 * (1.0 - grow) + 0.5, Color::WHITE.a(0.65 * (1.0 - grow)));
            }
            _ => {
                self.old = None;
                ui.c.image(&img, m, 1.0);
            }
        }
        self.glass(ui, app, m);
        let (was, from) = (ui.c.backdrop.take(), ui.c.origin);
        ui.c.backdrop = self.behind.as_ref().map(|b| b.pic.clone());
        ui.c.origin = (-m.x * ui.c.scale, -m.y * ui.c.scale);
        ui.c.translate(m.x, m.y);
        let k = m.w / 1536.0;
        ui.c.zoom(k, 0.0, 0.0);
        let (quiet, mouse) = (ui.quiet, ui.mouse.take());
        ui.quiet = true;
        let room = rect(0.0, 0.0, 1536.0, 864.0);
        if self.step >= WIDGETS {
            let list = self.chosen(self.set);
            let light = app.wall.brightness(room, room);
            // The last step has words where they stand.
            let seen = ui.on(ui::id("widgets seen"), self.step != END);
            for (i, p) in list.iter().enumerate() {
                let Some(d) = art::find(&p.id) else { continue };
                let t = ui.spring_from(ui::id(("falls", self.set, i)), 0.0, 1.0, 0.55 + 0.09 * i as f32, 0.72);
                let s = p.scale * (0.7 + 0.3 * t);
                let (w, h) = (d.size.0 * s, d.size.1 * s);
                ui.c.layer(None, t.clamp(0.0, 1.0) * seen);
                ui.scope = 50 + i as u64;
                preview::widget(ui, d, p, rect(room.w * p.x - w / 2.0, room.h * p.y - h / 2.0 + 40.0 * (1.0 - t), w, h), light);
                ui.c.unlayer();
            }
        }
        let bar = app.store.of(TASKBAR);
        if self.step >= BAR && bar.is_enabled {
            let t = ui.spring_from(ui::id(("bar in", bar.theme(), &bar.taskbar_edge)), 0.0, 1.0, 0.5, 0.78);
            let far = 110.0 * (1.0 - t);
            let (dx, dy) = match preview::edge_of(&bar) {
                0 => (-far, 0.0),
                1 => (0.0, -far),
                2 => (far, 0.0),
                _ => (0.0, far),
            };
            ui.scope = 40;
            ui.c.translate(dx, dy);
            preview::taskbar(ui, &bar, room);
            ui.c.pop();
        }
        ui.scope = 0;
        (ui.quiet, ui.mouse) = (quiet, mouse);
        ui.c.pop();
        ui.c.pop();
        (ui.c.backdrop, ui.c.origin) = (was, from);
        ui.c.unlayer();
        ui.c.stroke(m, radius, 1.0, Color::WHITE.a(0.14 * small));
    }

    /// What the glass of the bar sees, at the size the desktop has now.
    fn glass(&mut self, ui: &Ui, app: &App, m: Rect) {
        let Some(still) = &app.wall.still else { return };
        let s = ui.c.scale;
        let key = (app.store.wallpaper(), (m.w * s) as u32, (m.h * s) as u32);
        // While it moves the last one is close enough.
        let moving = self.behind.as_ref().is_some_and(|b| b.key.0 == key.0) && ui.spring_value(ui::id("near")).is_some_and(|v| v > 0.002 && v < 0.998);
        if moving || self.behind.as_ref().is_some_and(|b| b.key == key) {
            return;
        }
        let gpu = velvet_shell::gpu();
        if self.pass.is_none() {
            self.pass = GlassPass::new(&gpu).ok().map(Rc::new);
        }
        let Some(pass) = &self.pass else { return };
        let made = velvet_gfx::Canvas::offscreen(&gpu, m.w * s, m.h * s, 1.0, Color::BLACK, |c| c.image(still, c.bounds(), 1.0)).and_then(|i| Backdrop::from_image(&gpu, pass, &i));
        self.behind = made.ok().map(|b| Behind { key, pic: Rc::new(b) });
    }

    fn chosen(&self, set: usize) -> Vec<Placed> {
        match set {
            0 => self.had.clone().unwrap_or_default(),
            1 => vec![],
            i => widgets_of(&LOOKS[i - 2]),
        }
    }

    fn head(ui: &Ui, x: f32, y: f32, title: &str, about: &str, ink: Ink) {
        ui.c.text(title, rect(x, y, 700.0, 34.0), &Font::new(DISPLAY, 25.0, 690), ink.text, Align::Left, VAlign::Middle);
        ui.c.text(about, rect(x, y + 33.0, 700.0, 22.0), &Font::ui(13.5), ink.text.fade(0.72), Align::Left, VAlign::Middle);
    }

    fn choose_wall(&mut self, ui: &mut Ui, app: &mut App, look: &Look) {
        let (all, ink) = (ui.c.bounds(), look.ink);
        ui.c.fill(rect(0.0, all.h - 400.0, all.w, 430.0), 0.0, Paint::down(rect(0.0, all.h - 400.0, all.w, 400.0), Color::BLACK.a(0.0), Color::BLACK.a(0.86)));
        let now = app.store.wallpaper();
        let list: Vec<&scenes::Scene> = scenes::SCENES.iter().collect();
        let at = list.iter().position(|s| now == format!("scene:{}", s.id));
        let title = at.map_or("Tu fondo de ahora".into(), |i| list[i].title.to_owned());
        ui.c.text("Elige tu fondo", rect(40.0, all.h - 308.0, 700.0, 26.0), &Font::ui(15.0).weight(560), ink.text.fade(0.75), Align::Left, VAlign::Middle);
        let t = ui.spring_from(ui::id(("title", &title)), 0.0, 1.0, 0.6, 1.0);
        ui.c.text(&title, rect(40.0 + 26.0 * (1.0 - t), all.h - 284.0, all.w - 80.0, 58.0), &Font::new(DISPLAY, 44.0, 720), ink.text.fade(t), Align::Left, VAlign::Middle);
        let (w, h, gap) = (176.0, 104.0, 12.0);
        let wide = list.len() as f32 * (w + gap) - gap;
        let view = all.w - 80.0;
        let id = ui::id("row at");
        let most = (wide - view).max(0.0);
        // The wheel moves the row; choosing one brings it to the middle.
        let was = ui.spring_value(ui::id("row to")).unwrap_or_else(|| at.map_or(0.0, |i| i as f32 * (w + gap) - view / 2.0 + w / 2.0).clamp(0.0, most));
        let mut to = (was - ui.wheel * 190.0).clamp(0.0, most);
        let mut pick = None;
        if ui.key(VK_RIGHT.0) {
            pick = Some(at.map_or(0, |i| (i + 1) % list.len()));
        }
        if ui.key(VK_LEFT.0) {
            pick = Some(at.map_or(0, |i| (i + list.len() - 1) % list.len()));
        }
        let off = ui.spring(id, to, 0.42, 1.0);
        let y = all.h - 200.0;
        let mut from = (all.cx(), y);
        for (i, s) in list.iter().enumerate() {
            let b = rect(40.0 + i as f32 * (w + gap) - off, y, w, h);
            if b.right() < -20.0 || b.x > all.w + 20.0 {
                continue;
            }
            let (a, over, q) = ui.pressable(ui::id(("scene", s.id)), b);
            let on = ui.on(ui::id(("scene on", s.id)), at == Some(i));
            let q = q.inset(-3.0 * over.max(on));
            ui.c.shadow(q, 13.0, 18.0, 6.0, Color::BLACK.a(0.5));
            let img = app.library.thumb(ui, &velvet_core::library::Wallpaper::scene(s.id, s.title));
            kit::photo(ui, img.as_ref(), q, 13.0, "\u{E91B}", ink);
            ui.c.stroke(q.inset(-3.0), 16.0, 2.0, Color::WHITE.a(on));
            if a.clicked {
                pick = Some(i);
            }
            if pick == Some(i) {
                from = (b.cx(), b.cy());
            }
        }
        if let Some(i) = pick.filter(|i| at != Some(*i)) {
            self.old = app.wall.image().cloned().map(|o| (o, from, ui.time));
            to = (i as f32 * (w + gap) - view / 2.0 + w / 2.0).clamp(0.0, most);
            app.store.show(&format!("scene:{}", list[i].id), list[i].title, None);
        }
        ui.keep(ui::id("row to"), to);
    }

    fn choose_bar(&mut self, ui: &mut Ui, app: &mut App, r: Rect, look: &Look) {
        let ink = look.ink;
        Self::head(ui, r.x, r.y, "Tu barra de tareas", "Con tus programas, tus colores y en el borde que quieras.", ink);
        let bar = app.store.of(TASKBAR);
        let now = if bar.is_enabled { bar.theme().to_owned() } else { String::new() };
        let names: Vec<&str> = std::iter::once("").chain(TASKBAR_THEMES.iter().copied()).collect();
        let shots: Vec<_> = names.iter().map(|n| velvet_core::mods::Mod { selected_theme: Some(n.to_string()), taskbar_edge: "bottom".into(), taskbar_align: "center".into(), show_labels: false, disabled_parts: crate::mods::FEW.map(String::from).into(), ..bar.clone() }).collect();
        let pick = self.cards(ui, app, rect(r.x, r.y + 66.0, r.w, 62.0), &names, &now, |n| if n.is_empty() { "La de Windows" } else { n }, |i| (i > 0).then(|| What::Bar(&shots[i])), 0.56, look);
        if let Some(i) = pick {
            app.store.change(TASKBAR, |m| {
                m.is_enabled = i > 0;
                if i > 0 {
                    m.selected_theme = Some(names[i].into());
                }
            });
        }
        if !bar.is_enabled {
            return;
        }
        let sides = ["Abajo", "Arriba", "Izquierda", "Derecha"];
        let edge = [3, 1, 0, 2].iter().position(|e| *e == preview::edge_of(&bar)).unwrap_or(0);
        if let Some(i) = ui.segmented(ui::id("edge"), rect(r.right() - 330.0, r.y + 10.0, 330.0, 34.0), &sides, edge, ink) {
            app.store.change(TASKBAR, |m| m.taskbar_edge = ["bottom", "top", "left", "right"][i].into());
        }
        let wide = 330.0;
        if r.w > 1060.0 {
            let place = rect(r.right() - 330.0 - 24.0 - wide, r.y + 12.0, wide, 30.0);
            let auto = if let skin::Skin::Solid(c) = skin::Skin::of_panel(&velvet_core::mods::Mod { bar_color: String::new(), ..bar.clone() }) { c } else { skin::Skin::GRAPHITE };
            let (now, mut touched) = (Color::parse(&bar.bar_color), false);
            let (mut c, _) = ui.swatches(ui::id("bar color"), place, &kit::swatches(), now, auto, &mut touched, ink);
            self.palette ^= touched;
            if self.palette {
                // Up, over the little desktop: there is no room below.
                let b = rect(place.x - 14.0, place.y - 196.0, place.w + 28.0, 184.0);
                ui.c.shadow(b, 16.0, 30.0, 10.0, Color::BLACK.a(0.5));
                ui.c.fill(b, 16.0, look.raised());
                c = ui.color_picker(ui::id("bar own"), b.inset(14.0), now.unwrap_or(auto)).map(Some).or(c);
            }
            if let Some(c) = c {
                app.store.change(TASKBAR, |m| m.bar_color = c.map(|c| c.to_hex()).unwrap_or_default());
            }
        }
    }

    fn choose_widgets(&mut self, ui: &mut Ui, app: &mut App, r: Rect, look: &Look) {
        Self::head(ui, r.x, r.y, "Widgets", "Piezas sueltas sobre el fondo. Luego las mueves, las cambias y hay muchas más.", look.ink);
        let names: Vec<String> = ["Los que tienes", "Ninguno"].into_iter().chain(LOOKS.iter().map(|l| l.name)).map(String::from).collect();
        let had = self.had.as_ref().is_some_and(|h| !h.is_empty());
        let names: Vec<&str> = names.iter().skip(!had as usize).map(|s| s.as_str()).collect();
        let first = !had as usize;
        let sets: Vec<Vec<Placed>> = (0..names.len()).map(|i| self.chosen(i + first)).collect();
        let now = names[self.set - first].to_owned();
        let pick = self.cards(ui, app, rect(r.x, r.y + 66.0, r.w, 62.0), &names, &now, |n| n, |i| (!sets[i].is_empty()).then(|| What::Widgets(&sets[i])), 0.075, look);
        if let Some(i) = pick {
            self.set = i + first;
            app.store.set_widgets(sets[i].clone());
        }
    }

    /// A row of little desktops with their names under them.
    #[allow(clippy::too_many_arguments)]
    fn cards<'a, 'b>(&mut self, ui: &mut Ui, app: &App, r: Rect, names: &[&'a str], now: &str, label: impl Fn(&'a str) -> &'a str, what: impl Fn(usize) -> Option<What<'b>>, zoom: f32, look: &Look) -> Option<usize> {
        let (gap, n) = (11.0, names.len() as f32);
        let w = (r.w - gap * (n - 1.0)) / n;
        let name = app.store.wallpaper();
        let wall = app.wall.still.clone();
        let mut out = None;
        for (i, t) in names.iter().enumerate() {
            let b = rect(r.x + i as f32 * (w + gap), r.y, w, r.h + 26.0);
            let (a, over, q) = ui.pressable(ui::id(("card", self.step, i)), b);
            let q = Rect { h: q.h - 26.0, ..q };
            match what(i) {
                Some(x) => {
                    // Widgets are seen whole; the bar, close.
                    let zoom = if zoom < 0.1 { w / 1536.0 } else { zoom };
                    let img = self.shots.get(ui, &format!("intro{}-{i}", self.step), &x, wall.as_ref().map(|w| (w, name.as_str())), (w, r.h), zoom);
                    kit::photo(ui, img.as_ref(), q, 11.0, "", look.ink);
                }
                None => {
                    kit::photo(ui, wall.as_ref(), q, 11.0, "", look.ink);
                    ui.c.fill(q, 11.0, Color::BLACK.a(0.35));
                }
            }
            let on = ui.on(ui::id(("card on", self.step, i)), *t == now);
            ui.c.stroke(q.inset(-3.0), 14.0, 2.0, Color::WHITE.a(on));
            ui.c.stroke(q, 11.0, 1.0, Color::WHITE.a(0.10 + 0.25 * over));
            ui.c.text(label(t), rect(b.x - 4.0, b.bottom() - 21.0, b.w + 8.0, 20.0), &Font::ui(12.0).weight(if on > 0.5 { 620 } else { 460 }), look.ink.text.fade(0.72 + 0.28 * on), Align::Center, VAlign::Middle);
            if a.clicked {
                out = Some(i);
            }
        }
        out
    }

    fn choose_pace(&mut self, ui: &mut Ui, app: &mut App, r: Rect, look: &Look) {
        let ink = look.ink;
        Self::head(ui, r.x, r.y, "A tu ritmo", "Lo puedes cambiar cuando quieras en Ajustes.", ink);
        let slow = app.store.performance.optimized;
        let w = ((r.w * 0.56 - 12.0) / 2.0).min(330.0);
        for (i, (g, t, s)) in [("\u{E945}", "Con todo", "Fondos y animaciones en movimiento"), ("\u{E7FC}", "Optimizado", "Quieto y ligero, para jugar o equipos modestos")].into_iter().enumerate() {
            let b = rect(r.x + i as f32 * (w + 12.0), r.y + 70.0, w, 84.0);
            let (a, over, q) = ui.pressable(ui::id(("pace", i)), b);
            let on = ui.on(ui::id(("pace on", i)), slow == (i == 1));
            ui.c.fill(q, 15.0, Color::WHITE.a(0.07 + 0.05 * over + 0.05 * on));
            ui.c.stroke(q, 15.0, 1.0 + on, Color::WHITE.a(0.10).mix(ink.accent, on));
            ui.c.icon(g, rect(q.x + 16.0, q.y + 14.0, 24.0, 24.0), 19.0, ink.text.mix(ink.accent, on));
            ui.c.text(t, rect(q.x + 50.0, q.y + 14.0, q.w - 60.0, 24.0), &Font::ui(15.0).weight(640), ink.text, Align::Left, VAlign::Middle);
            ui.c.text(s, rect(q.x + 50.0, q.y + 38.0, q.w - 62.0, 38.0), &Font::ui(12.5).wrap().lead(1.2), ink.soft(), Align::Left, VAlign::Top);
            if a.clicked && slow != (i == 1) {
                app.store.performance.optimized = i == 1;
                app.store.touch(PERFORMANCE);
            }
        }
        let x = r.x + 2.0 * (w + 12.0) + 22.0;
        let s = &mut app.store.settings;
        let mut changed = false;
        for (i, (t, on)) in [("Abrir Velvet al encender el PC", s.startup), ("Pausar el fondo cuando algo lo tapa", s.fullscreen_pause == rule::PAUSE)].into_iter().enumerate() {
            let y = r.y + 70.0 + i as f32 * 44.0;
            ui.c.text(t, rect(x, y, r.right() - x - 60.0, 38.0), &Font::ui(14.0).weight(520), ink.text, Align::Left, VAlign::Middle);
            if ui.switch(ui::id(("wish", i)), rect(r.right() - 42.0, y + 7.0, 42.0, 24.0), on, ink) {
                if i == 0 { s.startup = !on } else { s.fullscreen_pause = if on { rule::IGNORE } else { rule::PAUSE } }
                changed = true;
            }
        }
        if changed {
            crate::settings::set_startup(app.store.settings.startup, app.alone);
            app.store.touch(SETTINGS);
        }
    }

    fn farewell(&mut self, ui: &mut Ui, look: &Look) {
        let (all, ink) = (ui.c.bounds(), look.ink);
        ui.c.fill(all, 0.0, Paint::down(all, Color::BLACK.a(0.42), Color::BLACK.a(0.86)));
        ui.c.text("Ya es tuyo", rect(0.0, all.h * 0.30, all.w, 96.0), &Font::new(DISPLAY, (all.w * 0.062).clamp(54.0, 92.0), 740), ink.text, Align::Center, VAlign::Middle);
        ui.c.text("Tu escritorio ya se ve así. Estas tres cosas te vendrán bien:", rect(0.0, all.h * 0.30 + 104.0, all.w, 28.0), &Font::ui(16.0), ink.text.fade(0.82), Align::Center, VAlign::Middle);
        let w = (all.w - 80.0).min(960.0) / 3.0;
        for (i, (g, t, s)) in [("\u{E790}", "Mods", "Menú de inicio, centro de control, isla y escritorios completos"), ("\u{E962}", "Clic derecho", "Sobre un widget o la barra, para cambiarlos ahí mismo"), ("\u{E713}", "Junto al reloj", "El icono de Velvet cambia el fondo, lo pausa y abre esta ventana")].into_iter().enumerate() {
            let t0 = ui.spring_from(ui::id(("tip", i)), 0.0, 1.0, 0.6 + 0.16 * i as f32, 0.9);
            let b = rect(all.cx() - 1.5 * w + i as f32 * w, all.h * 0.30 + 168.0 + 30.0 * (1.0 - t0), w, 120.0);
            ui.c.layer(None, t0.clamp(0.0, 1.0));
            ui.c.icon(g, rect(b.x, b.y, b.w, 30.0), 22.0, ink.text);
            ui.c.text(t, rect(b.x, b.y + 36.0, b.w, 24.0), &Font::ui(15.0).weight(640), ink.text, Align::Center, VAlign::Middle);
            ui.c.text(s, rect(b.x + 28.0, b.y + 62.0, b.w - 56.0, 44.0), &Font::ui(13.0).wrap().lead(1.3), ink.text.fade(0.78), Align::Center, VAlign::Top);
            ui.c.unlayer();
        }
    }
}

#[test]
fn a_new_welcome_is_not_taken_for_an_ended_one() {
    let mut i = Intro::new();
    assert_eq!(i.gone(500.0), None);
    i.over = Some(500.0);
    assert_eq!((i.gone(500.0), i.gone(502.0)), (Some(0.0), Some(1.0)));
}
