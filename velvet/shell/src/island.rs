//! The island at the top of the screen: the time, what is playing, notifications, volume and charging, with up to four
//! pods a side (app drawers, song lists, photos). Everything is one liquid shape that stretches with springs.
use crate::skin::{self, Skin};
use crate::sys::{music, notes};
use crate::world::{self, Topic};
use crate::{apps, monitors, player, popup, tasks};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};
use velvet_core::island::{Island, Pod};
use velvet_gfx::canvas::Paint;
use velvet_gfx::controls::{Ink, Scroll};
use velvet_gfx::window::{self, Kind, View, Window};
use velvet_gfx::{Align, Color, Face, Font, GlassStyle, Image, Rect, Ui, VAlign, rect, ui};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::*;

const BAR: f32 = 34.0;
const POD: f32 = 44.0;
const SHOULDER: f32 = 14.0;
/// Seconds that a paused song keeps its place, and that things stay after the pointer leaves.
const PAUSE: f32 = 5.0;
const LEAVE: f32 = 0.38;

/// Name, top and bottom colours.
pub const THEMES: &[(&str, &str, u32, u32)] = &[
    ("negro", "Negro", 0x000000, 0x000000),
    ("grafito", "Grafito", 0x34353B, 0x1C1D21),
    ("humo", "Humo", 0x101014, 0x101014),
    ("medianoche", "Medianoche", 0x1B2652, 0x0B1028),
    ("aurora", "Aurora", 0x4A2A8A, 0x0F5A6E),
    ("oceano", "Océano", 0x0F6C8C, 0x0A2F45),
    ("bosque", "Bosque", 0x2B5A3D, 0x11281B),
    ("atardecer", "Atardecer", 0xC4456C, 0xE58A4E),
    ("blanco", "Blanco", 0xFFFFFF, 0xECEEF3),
    ("rosa", "Rosa", 0xFBD3E2, 0xF4B2CB),
    ("cancion", "Color de la canción", 0x24242A, 0x0E0E12),
    ("cristal", "Liquid Glass", 0, 0),
    ("personalizado", "Tu color", 0, 0),
];

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum State {
    Idle,
    Mini,
    Player,
    Home,
    Notify,
    Osd,
}

impl State {
    /// Width, height and roundness.
    fn size(self) -> (f32, f32, f32) {
        match self {
            State::Idle => (138.0, BAR, 17.0),
            State::Mini => (222.0, BAR, 17.0),
            State::Player => (408.0, 168.0, 36.0),
            State::Home => (424.0, 104.0, 32.0),
            State::Notify => (420.0, 86.0, 30.0),
            State::Osd => (320.0, BAR, 17.0),
        }
    }
}

const ALL: [State; 6] = [State::Idle, State::Mini, State::Player, State::Home, State::Notify, State::Osd];

pub struct Toast {
    pub app: String,
    pub id: String,
    pub title: String,
    pub body: String,
    pub icon: Option<Image>,
}

pub enum Osd {
    Volume(f32, bool),
    Charge(f32, bool),
}

#[derive(Default)]
struct PodState {
    open: bool,
    enter: Option<Instant>,
    leave: Option<Instant>,
    scroll: Scroll,
    songs: Rc<Vec<PathBuf>>,
}

pub struct View_ {
    pub cfg: Island,
    pub hover: bool,
    leave: Option<Instant>,
    toasts: Vec<Toast>,
    until: Option<Instant>,
    osd: Option<(Osd, Instant)>,
    paused: Option<Instant>,
    /// A song stopped from here does not come back until something plays.
    gone: Option<String>,
    pods: HashMap<String, PodState>,
    /// Pieces of the last frame, for the pointer.
    main: Rect,
    boxes: Vec<(String, Rect)>,
    pub state: State,
    /// For the reviewing pictures.
    pub force: Option<State>,
    tall: bool,
    /// The glass shows its light face.
    light: Option<bool>,
}

struct Live {
    win: Rc<Window>,
    monitor: isize,
}

thread_local! {
    static LIVE: RefCell<Option<Live>> = const { RefCell::new(None) };
    static LAST: Cell<(f32, bool, bool)> = const { Cell::new((-1.0, false, false)) };
}

impl View_ {
    pub fn new(cfg: Island) -> View_ {
        View_ {
            cfg,
            hover: false,
            leave: None,
            toasts: vec![],
            until: None,
            osd: None,
            paused: None,
            gone: None,
            pods: HashMap::new(),
            main: Rect::default(),
            boxes: vec![],
            state: State::Idle,
            force: None,
            tall: false,
            light: None,
        }
    }

    /// Light or dark glass, by what is behind the island at rest: opening a piece never changes the colour of the whole.
    fn lit(&mut self, ui: &Ui) -> Face {
        let (s, o) = (ui.c.scale, ui.c.origin);
        let strip = rect(ui.c.w / 2.0 - 130.0, 0.0, 260.0, BAR);
        let b = ui.c.backdrop.as_ref().map_or(0.0, |b| b.brightness(rect(o.0 + strip.x * s, o.1 + strip.y * s, strip.w * s, strip.h * s)));
        // It takes a clear change to turn: videos move around the middle.
        let light = b > match self.light {
            None => 0.5,
            Some(true) => 0.42,
            Some(false) => 0.58,
        };
        self.light = Some(light);
        if light { Face::Light } else { Face::Dark }
    }

    /// For the reviewing pictures.
    pub fn open_pod(&mut self, id: &str) {
        self.pods.entry(id.into()).or_default().open = true;
    }
    pub fn set_songs(&mut self, id: &str, songs: Vec<PathBuf>) {
        self.pods.entry(id.into()).or_default().songs = Rc::new(songs);
    }

    pub fn toast(&mut self, t: Toast) {
        self.toasts.push(t);
        if self.toasts.len() == 1 {
            self.until = Some(Instant::now() + Duration::from_millis(5200));
        }
    }

    pub fn osd(&mut self, o: Osd) {
        let ms = if matches!(o, Osd::Charge(..)) { 2400 } else { 1600 };
        self.osd = Some((o, Instant::now() + Duration::from_millis(ms)));
    }

    fn wanted(&mut self, ui: &mut Ui) -> State {
        let now = Instant::now();
        if let Some(t) = self.until {
            if now < t {
                ui.after((t - now).as_secs_f32());
            } else if self.main.contains(ui.mouse.unwrap_or((-1.0, 0.0)).0, ui.mouse.unwrap_or((0.0, -1.0)).1) {
                ui.after(1.0); // still reading it
            } else {
                self.next_toast();
            }
        }
        if !self.toasts.is_empty() {
            return State::Notify;
        }
        if let Some((_, t)) = &self.osd {
            if now < *t {
                ui.after((*t - now).as_secs_f32());
                return State::Osd;
            }
            self.osd = None;
        }
        let m = world::read(|d| (d.music.active, d.music.playing, d.music.title.clone()));
        if m.1 && self.gone.as_ref().is_some_and(|g| *g != m.2) {
            self.gone = None;
        }
        let active = m.0 && self.gone.is_none();
        if self.hover {
            return if active { State::Player } else { State::Home };
        }
        if !active {
            return State::Idle;
        }
        if m.1 {
            self.paused = None;
            return State::Mini;
        }
        let left = PAUSE - self.paused.get_or_insert(now).elapsed().as_secs_f32();
        if left > 0.0 {
            ui.after(left);
            State::Mini
        } else {
            State::Idle
        }
    }

    fn next_toast(&mut self) {
        if !self.toasts.is_empty() {
            self.toasts.remove(0);
        }
        self.until = (!self.toasts.is_empty()).then(|| Instant::now() + Duration::from_millis(5200));
    }

    fn colors(&self) -> (Color, Color) {
        let t = THEMES.iter().find(|t| t.0 == self.cfg.theme).unwrap_or(&THEMES[0]);
        match t.0 {
            "personalizado" => {
                let c = Color::parse(&self.cfg.color).unwrap_or(Color::hex(0x7A5CFF));
                (c, c.mix(Color::BLACK, 0.28))
            }
            "cancion" => match world::read(|d| d.music.accent.filter(|_| d.music.active)) {
                Some(c) => (c.mix(Color::BLACK, 0.38), c.mix(Color::BLACK, 0.74)),
                None => (Color::hex(t.2), Color::hex(t.3)),
            },
            "humo" => (Color::hex(t.2).a(0.66), Color::hex(t.3).a(0.66)),
            _ => (Color::hex(t.2), Color::hex(t.3)),
        }
    }

    fn open_size(&self, p: &Pod, room: f32) -> (f32, f32) {
        match p.kind.as_str() {
            "music" => {
                let n = self.pods.get(&p.id).map_or(0, |s| s.songs.len());
                (308.0, 132.0 + if n == 0 { 40.0 } else { n.min(7) as f32 * 32.0 })
            }
            "photo" => match photo(p) {
                Some(i) => {
                    let (w, h) = ((room.clamp(180.0, 480.0) - 16.0), 320.0);
                    let k = (w / i.w).min(h / i.h);
                    ((i.w * k + 16.0).round(), (i.h * k + 16.0).round())
                }
                None => (230.0, 92.0),
            },
            _ => {
                let n = p.apps.len().min(Island::MAX_APPS);
                if n == 0 {
                    return (230.0, 92.0);
                }
                let (cols, rows) = (n.min(3), n.div_ceil(3));
                ((24.0 + cols as f32 * 84.0).max(170.0), 46.0 + rows as f32 * 84.0)
            }
        }
    }

    /// `w` is the width of the screen; everything hangs from its top edge, in the middle.
    pub fn draw(&mut self, ui: &mut Ui) {
        let (cx, now) = ((ui.c.w / 2.0).round(), Instant::now());
        let hidden = self.cfg.hidden;
        let mouse = ui.mouse;
        let at = |r: &Rect| mouse.is_some_and(|(x, y)| r.contains(x, y));

        // The pointer over the island, and a moment after it leaves.
        if at(&self.main) && !hidden {
            (self.hover, self.leave) = (true, None);
        } else if self.hover {
            let t = *self.leave.get_or_insert(now);
            let left = LEAVE - (now - t).as_secs_f32();
            if left <= 0.0 { self.hover = false } else { ui.after(left) }
        }
        let list: Vec<Pod> = self.cfg.pods.iter().filter(|p| p.kind != "whatsapp" || whatsapp().is_some()).cloned().collect();
        for p in &list {
            let over = self.boxes.iter().any(|b| b.0 == p.id && at(&b.1)) && !hidden;
            let s = self.pods.entry(p.id.clone()).or_default();
            if over {
                s.leave = None;
                if !s.open && p.kind != "whatsapp" {
                    // Sweeping along the edge does not open everything on the way.
                    let left = 0.09 - (now - *s.enter.get_or_insert(now)).as_secs_f32();
                    if left <= 0.0 { s.open = true } else { ui.after(left) }
                }
            } else {
                s.enter = None;
                if s.open && !self.boxes.is_empty() && mouse.is_some() | s.leave.is_some() | crate_live() {
                    let left = LEAVE - (now - *s.leave.get_or_insert(now)).as_secs_f32();
                    if left <= 0.0 { s.open = false } else { ui.after(left) }
                }
            }
        }

        let st = self.force.unwrap_or_else(|| self.wanted(ui));
        self.state = st;
        let joined = self.cfg.joined;
        let sh = if joined { SHOULDER } else { 9.0 };
        let gap = if joined { 0.0 } else { sh * 2.0 + 6.0 };
        let first = if joined { 0.0 } else { SHOULDER + sh + 6.0 };
        let (tw, th, tr) = st.size();
        let (w, h) = (ui.spring(ui::id("w"), tw, 0.42, 0.72), ui.spring(ui::id("h"), th, 0.42, 0.74).max(BAR - 4.0));
        let away = ui.spring(ui::id("away"), hidden as u8 as f32, 0.4, 0.86);

        // Everything outward from the middle, from the sizes of this very frame.
        struct Piece {
            r: Rect,
            k: f32,
            pod: Option<usize>,
            goal: (f32, f32),
        }
        let mut pieces = vec![Piece { r: rect(cx - w / 2.0, 0.0, w, h), k: tr, pod: None, goal: (tw, th) }];
        let mut tallest = th;
        for side in ["left", "right"] {
            let of: Vec<usize> = (0..list.len()).filter(|i| (list[*i].side == "right") == (side == "right")).take(4).collect();
            let mut edge = w / 2.0 + first;
            for (n, i) in of.iter().enumerate() {
                let p = &list[*i];
                let open = self.pods[&p.id].open;
                let rest = (of.len() - 1 - n) as f32 * (POD + gap);
                let goal = if open { self.open_size(p, cx - edge - rest - 24.0) } else { (POD, BAR) };
                tallest = tallest.max(goal.1);
                let pw = ui.spring_from(ui::id((&p.id, "w")), 0.0, goal.0, 0.42, 0.76).max(0.0);
                let ph = ui.spring_from(ui::id((&p.id, "h")), BAR, goal.1, 0.42, 0.78).max(BAR - 4.0);
                let x = if side == "left" { cx - edge - pw } else { cx + edge };
                pieces.push(Piece { r: rect(x, 0.0, pw, ph), k: if open { 26.0 } else { 17.0 }, pod: Some(*i), goal });
                edge += pw + gap;
            }
        }
        pieces.sort_by(|a, b| a.r.x.total_cmp(&b.r.x));

        // Out of the way: up, leaving only a handle.
        ui.c.translate(0.0, -away * (BAR + 14.0));
        ui.c.layer(None, 1.0 - away.clamp(0.0, 1.0) * 0.6);

        // ---------- The shape ----------
        let (c1, c2) = self.colors();
        let glass = self.cfg.theme == "cristal";
        let runs: Vec<Vec<(f32, f32, f32, f32)>> = {
            let cut: Vec<_> = pieces.iter().map(|p| (p.r.x, p.r.right(), p.r.h, p.k)).collect();
            if joined { vec![cut] } else { cut.into_iter().map(|c| vec![c]).collect() }
        };
        for p in &pieces {
            let up = ((p.r.h - BAR) / 60.0).clamp(0.0, 1.0);
            if up > 0.02 {
                ui.c.shadow(p.r, p.k, 22.0, 6.0, Color::BLACK.a(0.34 * up));
            }
        }
        let mut text = if (c1.luma() + c2.luma()) / 2.0 > 0.62 { Color::hex(0x141418) } else { Color::WHITE };
        if glass {
            let g = GlassStyle { merge: 26.0, face: Some(self.lit(ui)), ..GlassStyle::REGULAR.solid(self.cfg.glass_opacity as f32 / 100.0) };
            let shapes: Vec<(Rect, f32)> = pieces.iter().map(|p| (rect(p.r.x, -40.0, p.r.w, p.r.h + 40.0), p.k)).collect();
            text = ui.c.glass_group(&shapes, &g);
        } else {
            for (n, run) in runs.iter().enumerate() {
                let s = if joined || pieces[n].pod.is_none() { SHOULDER } else { sh };
                let low = run.iter().map(|r| r.2).fold(0.0, f32::max);
                ui.c.shape(&outline(run, s), 0.0, Paint::down(rect(0.0, 0.0, 1.0, low.max(120.0)), c1, c2));
            }
        }
        let ink = Ink::new(text, world::read(|d| d.music.accent).filter(|_| self.state != State::Home).unwrap_or(skin::accent()));

        // ---------- What each piece holds ----------
        let mut boxes = vec![];
        for p in &pieces {
            let r = p.r;
            match p.pod {
                None => {
                    self.main = rect(r.x - 4.0, 0.0, r.w + 8.0, r.h + 4.0);
                    ui.c.layer_round(rect(r.x, -40.0, r.w, r.h + 40.0), p.k, 1.0);
                    for s in ALL {
                        let k = ui.spring(ui::id(("on", s)), (s == st) as u8 as f32, if s == st { 0.34 } else { 0.16 }, 1.0).clamp(0.0, 1.0);
                        if k > 0.01 {
                            let (sw, shh, _) = s.size();
                            let b = rect((cx - sw / 2.0).round(), ((r.h - shh) / 2.0).min(0.0), sw, shh);
                            ui.c.layer(None, k);
                            ui.c.zoom(0.94 + 0.06 * k, cx, shh / 2.0);
                            self.face(ui, s, b, ink, s == st && !hidden);
                            ui.c.pop();
                            ui.c.unlayer();
                        }
                    }
                    ui.c.unlayer();
                }
                Some(i) => {
                    let pod = &list[i];
                    boxes.push((pod.id.clone(), rect(r.x - gap / 2.0, 0.0, r.w + gap, r.h + 4.0)));
                    let open = ui.on(ui::id((&pod.id, "open")), self.pods[&pod.id].open);
                    ui.c.layer_round(rect(r.x, -40.0, r.w, r.h + 40.0), p.k.min(r.w / 2.0), 1.0);
                    if open < 0.99 {
                        ui.c.layer(None, 1.0 - open);
                        self.closed(ui, pod, rect(r.cx() - POD / 2.0, 0.0, POD, BAR), ink);
                        ui.c.unlayer();
                    }
                    if open > 0.01 {
                        ui.c.layer(None, open);
                        self.opened(ui, pod, rect((r.cx() - p.goal.0 / 2.0).round(), 0.0, p.goal.0, p.goal.1), ink);
                        ui.c.unlayer();
                    }
                    ui.c.unlayer();
                }
            }
        }
        self.boxes = boxes;
        ui.c.unlayer();
        ui.c.pop();

        // Handle to bring it back, and the button that hides it.
        let ends = (pieces[0].r.x, pieces[pieces.len() - 1].r.right());
        if away > 0.5 {
            let r = rect(cx - 40.0, 0.0, 80.0, 14.0);
            let a = ui.area(ui::id("back"), r);
            let k = ui.on(ui::id("backh"), a.hover);
            let b = rect(cx - 24.0 - 6.0 * k, 3.0, 48.0 + 12.0 * k, 4.0 + 2.0 * k);
            ui.c.fill(b.inset(-1.0), 4.0, Color::BLACK.a(0.35));
            ui.c.fill(b, 3.0, Color::WHITE.a(0.55 + 0.4 * k));
            if a.clicked {
                self.hide(false);
            }
            ui.shapes.push((r, 0.0));
        } else {
            for p in &pieces {
                ui.shapes.push((rect(p.r.x - 14.0, 0.0, p.r.w + 28.0, p.r.h + 6.0), 0.0));
            }
            let near = rect(ends.0 - 20.0, 0.0, ends.1 - ends.0 + 60.0, tallest.max(BAR));
            let k = ui.on(ui::id("tab"), at(&near) || at(&rect(ends.1, 0.0, 44.0, BAR)));
            let r = rect(ends.1 + if joined { SHOULDER } else { sh } + 2.0, 4.0, 24.0, 22.0);
            if k > 0.02 {
                let a = ui.area(ui::id("hide"), r);
                let f = ui.on(ui::id("hideh"), a.hover);
                ui.c.fill(r, 11.0, c1.mix(Color::BLACK, 0.2).a((0.55 + 0.4 * f) * k));
                ui.c.icon("\u{E70E}", r, 10.0, Color::WHITE.a(k));
                ui.shapes.push((r.inset(-2.0), 0.0));
                if a.clicked {
                    self.hide(true);
                }
            }
        }
    }

    fn hide(&mut self, on: bool) {
        self.cfg.hidden = on;
        self.hover = false;
        self.pods.values_mut().for_each(|p| p.open = false);
        let c = self.cfg.clone();
        window::timer(0, false, move || c.save());
    }

    /// The island in one of its states.
    fn face(&mut self, ui: &mut Ui, s: State, r: Rect, ink: Ink, live: bool) {
        let d = world::data();
        let bold = |z: f32| Font::ui(z).weight(620);
        let clock = format!("{}:{:02}", d.now.hour, d.now.minute);
        match s {
            State::Idle => {
                ui.c.text(&clock, r, &bold(14.0), ink.text, Align::Center, VAlign::Middle);
                ui.after(60.5 - d.now.second as f32);
            }
            State::Mini => {
                let c = rect(r.x + 7.0, r.y + 6.0, 22.0, 22.0);
                cover(ui, c, 6.5, ink);
                bars(ui, rect(r.right() - 34.0, r.y + 9.0, 22.0, 16.0), 5, &d.bands, d.music.playing, ink.accent);
                ui.c.text(&d.music.title, rect(c.right() + 9.0, r.y, r.w - 82.0, r.h), &Font::ui(12.5).weight(560), ink.text.fade(0.92), Align::Center, VAlign::Middle);
            }
            State::Player => {
                let c = rect(r.x + 18.0, r.y + 18.0, 62.0, 62.0);
                cover(ui, c, 14.0, ink);
                let x = c.right() + 14.0;
                let w = r.right() - x - 58.0;
                ui.c.text(&d.music.title, rect(x, c.y + 9.0, w, 22.0), &bold(16.0), ink.text, Align::Left, VAlign::Middle);
                ui.c.text(&d.music.artist, rect(x, c.y + 32.0, w, 18.0), &Font::ui(13.0), ink.soft(), Align::Left, VAlign::Middle);
                bars(ui, rect(r.right() - 48.0, c.cy() - 11.0, 28.0, 22.0), 5, &d.bands, d.music.playing, ink.accent);
                // Progress; it can be dragged.
                let y = c.bottom() + 18.0;
                let time = |s: f64| format!("{}:{:02}", s as u64 / 60, s as u64 % 60);
                let small = Font::ui(11.0);
                let t = rect(r.x + 58.0, y - 9.0, r.w - 116.0, 18.0);
                ui.c.text(&time(d.music.position), rect(r.x + 14.0, y - 9.0, 38.0, 18.0), &small, ink.soft(), Align::Center, VAlign::Middle);
                ui.c.text(&time(d.music.length), rect(r.right() - 52.0, y - 9.0, 38.0, 18.0), &small, ink.soft(), Align::Center, VAlign::Middle);
                let part = if d.music.length > 0.0 { (d.music.position / d.music.length) as f32 } else { 0.0 };
                if let Some(v) = line(ui, ui::id("seek"), t, part, ink)
                    && live
                    && d.music.length > 0.0
                {
                    music::send(music::Cmd::Seek(v as f64 * d.music.length));
                }
                if d.music.playing && live {
                    ui.after(0.5);
                }
                let by = r.bottom() - 34.0;
                use music::Cmd;
                for (i, (g, z)) in [("\u{E892}", 17.0), (if d.music.playing { "\u{E769}" } else { "\u{E768}" }, 22.0), ("\u{E893}", 17.0), ("\u{E71A}", 14.0)].into_iter().enumerate() {
                    let b = [-62.0, 0.0, 62.0, 124.0][i];
                    let b = rect(r.cx() + b - 21.0, by - 21.0, 42.0, 42.0);
                    let id = if live { ui::id(("play", i)) } else { ui::id(("old", i)) };
                    if ui.icon_button(id, b, g, z, ink).clicked && live {
                        match i {
                            0 => music::send(Cmd::Previous),
                            1 => music::send(Cmd::Toggle),
                            2 => music::send(Cmd::Next),
                            _ => {
                                self.gone = Some(d.music.title.clone());
                                self.hover = false;
                                if player::now().is_some() {
                                    player::stop();
                                } else if d.music.playing {
                                    music::send(Cmd::Toggle);
                                }
                            }
                        }
                    }
                }
            }
            State::Home => {
                ui.c.label(&clock, r.x + 26.0, r.y + 14.0, &Font::new("Segoe UI Variable Display", 38.0, 620).track(-14.0), ink.text, Align::Left);
                let mut day = format!("{} {} de {}", d.now.weekday_name(), d.now.day, d.now.month_name());
                if let Some(f) = day.get(..1).map(str::to_uppercase) {
                    day.replace_range(..1, &f);
                }
                ui.c.label(&day, r.x + 27.0, r.y + 66.0, &Font::ui(13.0), ink.soft(), Align::Left);
                let quick: [(&str, fn()); 4] = [
                    ("\u{F406}", || tasks::press(&[VK_LWIN, VK_SHIFT, VK_S])),
                    ("\u{E8EF}", || crate::open("calc.exe")),
                    ("\u{E713}", || crate::open("ms-settings:")),
                    ("\u{E72E}", || crate::sys::user::power(crate::sys::user::Power::Lock)),
                ];
                use windows::Win32::UI::Input::KeyboardAndMouse::{VK_LWIN, VK_S, VK_SHIFT};
                for (i, (g, f)) in quick.into_iter().enumerate() {
                    let b = rect(r.right() - 24.0 - (4 - i) as f32 * 49.0 + 5.0, r.cy() - 22.0, 44.0, 44.0);
                    ui.c.fill(b, 22.0, ink.fill());
                    let id = if live { ui::id(("quick", i)) } else { ui::id(("oldq", i)) };
                    if ui.icon_button(id, b, g, 18.0, ink).clicked && live {
                        self.hover = false;
                        window::timer(60, false, f);
                    }
                }
                ui.after(60.5 - d.now.second as f32);
            }
            State::Notify => {
                let Some(t) = self.toasts.first() else { return };
                let i = rect(r.x + 18.0, r.cy() - 23.0, 46.0, 46.0);
                match &t.icon {
                    Some(p) => ui.c.cover(p, i, 12.0, 1.0),
                    None => {
                        ui.c.fill(i, 12.0, ink.fill());
                        ui.c.icon("\u{EA8F}", i, 20.0, ink.text);
                    }
                }
                let x = i.right() + 14.0;
                let w = r.right() - x - 44.0;
                ui.c.text(&t.app, rect(x, r.y + 13.0, w, 15.0), &Font::ui(11.5), ink.soft(), Align::Left, VAlign::Middle);
                ui.c.text(&t.title, rect(x, r.y + 28.0, w, 20.0), &bold(14.5), ink.text, Align::Left, VAlign::Middle);
                ui.c.text(&t.body.replace('\n', " "), rect(x, r.y + 48.0, w, 19.0), &Font::ui(13.0), ink.text.fade(0.8), Align::Left, VAlign::Middle);
                let id = t.id.clone();
                let a = ui.area(ui::id(("note", live)), r);
                if ui.icon_button(ui::id(("shut", live)), rect(r.right() - 40.0, r.cy() - 14.0, 28.0, 28.0), "\u{E711}", 11.0, ink).clicked && live {
                    self.next_toast();
                } else if a.clicked && live {
                    if !id.is_empty() {
                        window::timer(0, false, move || apps::launch(&format!("shell:AppsFolder\\{id}")));
                    }
                    self.next_toast();
                }
            }
            State::Osd => {
                let Some((o, _)) = &self.osd else { return };
                let (v, name, glyph) = match o {
                    Osd::Volume(v, m) => (if *m { 0.0 } else { *v }, if *m { "Silencio".into() } else { format!("{:.0} %", v * 100.0) }, crate::bar::volume_glyph(*v, *m)),
                    Osd::Charge(v, on) => (*v, format!("{} {:.0} %", if *on { "Cargando" } else { "Batería" }, v * 100.0), if *on { "\u{E945}" } else { "\u{E83F}" }),
                };
                ui.c.icon(glyph, rect(r.x + 16.0, r.y, 20.0, r.h), 17.0, ink.text);
                let tw = ui.c.measure(&name, &bold(13.0), 200.0).0;
                ui.c.text(&name, rect(r.right() - tw - 18.0, r.y, tw + 2.0, r.h), &bold(13.0), ink.text, Align::Left, VAlign::Middle);
                let t = rect(r.x + 48.0, r.cy() - 3.0, r.w - 48.0 - tw - 34.0, 6.0);
                ui.c.fill(t, 3.0, ink.text.fade(0.2));
                let v = ui.spring(ui::id("osd"), v, 0.2, 1.0).clamp(0.0, 1.0);
                ui.c.fill(rect(t.x, t.y, (t.w * v).max(6.0), t.h), 3.0, if matches!(o, Osd::Charge(_, true)) { Color::hex(0x34C759) } else { ink.text });
            }
        }
    }

    /// The little drawing of a closed pod.
    fn closed(&mut self, ui: &mut Ui, p: &Pod, r: Rect, ink: Ink) {
        let c = r.center(22.0, 22.0);
        match p.kind.as_str() {
            "music" => {
                if player::now().is_some_and(|n| n.playing && n.list == p.id) {
                    let b = world::read(|d| d.bands.clone());
                    bars(ui, r.center(20.0, 15.0), 4, &b, true, ink.accent);
                } else {
                    ui.c.icon("\u{EC4F}", r, 16.0, ink.text);
                }
            }
            "photo" => match photo(p) {
                Some(i) => ui.c.cover(&i, c, 7.0, 1.0),
                None => ui.c.icon("\u{E91B}", r, 15.0, ink.text),
            },
            "whatsapp" => {
                let a = ui.area(ui::id((&p.id, "go")), r);
                if let Some(app) = whatsapp() {
                    match apps::icon(&app) {
                        Some(i) => ui.c.image(&i, c.inset(-1.0), 1.0),
                        None => ui.c.icon("\u{E8BD}", r, 16.0, ink.text),
                    }
                    if a.clicked {
                        apps::launch(&app);
                    }
                }
            }
            _ => match p.apps.len() {
                0 => ui.c.icon("\u{E71D}", r, 15.0, ink.text),
                1 => picture(ui, c, &p.apps[0], ink),
                _ => {
                    for (i, a) in p.apps.iter().take(4).enumerate() {
                        picture(ui, rect(c.x + (i % 2) as f32 * 11.5, c.y + (i / 2) as f32 * 11.5, 10.5, 10.5), a, ink);
                    }
                }
            },
        }
    }

    fn opened(&mut self, ui: &mut Ui, p: &Pod, r: Rect, ink: Ink) {
        let title = p.title.clone().filter(|t| !t.is_empty());
        let empty = |ui: &Ui, t: &str| ui.c.text(t, r.inset(16.0), &Font::ui(12.5), ink.soft(), Align::Center, VAlign::Middle);
        match p.kind.as_str() {
            "music" => {
                let songs = self.pods[&p.id].songs.clone();
                let now = player::now().filter(|n| n.list == p.id);
                let mine = now.is_some();
                let c = rect(r.x + 14.0, r.y + 14.0, 46.0, 46.0);
                match songs.get(now.as_ref().map_or(0, |n| n.at)).and_then(|s| apps::thumbnail(&s.to_string_lossy(), 160)) {
                    Some(i) => ui.c.cover(&i, c, 11.0, 1.0),
                    None => {
                        ui.c.fill(c, 11.0, ink.fill());
                        ui.c.icon("\u{EC4F}", c, 19.0, ink.soft());
                    }
                }
                let x = c.right() + 12.0;
                let count = match songs.len() {
                    0 => "Sin canciones".into(),
                    1 => "1 canción".into(),
                    n => format!("{n} canciones"),
                };
                ui.c.text(now.as_ref().map_or(&count, |n| &n.name), rect(x, c.y + 4.0, r.right() - x - 14.0, 20.0), &Font::ui(14.0).weight(620), ink.text, Align::Left, VAlign::Middle);
                ui.c.text(title.as_deref().unwrap_or("Tu música"), rect(x, c.y + 24.0, r.right() - x - 14.0, 17.0), &Font::ui(12.0), ink.soft(), Align::Left, VAlign::Middle);
                let on = now.as_ref().is_some_and(|n| n.playing);
                for (i, g) in ["\u{E892}", if on { "\u{E769}" } else { "\u{E768}" }, "\u{E893}", "\u{E71A}"].into_iter().enumerate() {
                    let b = rect(r.cx() - 82.0 + i as f32 * 42.0, r.y + 64.0, 38.0, 38.0);
                    if ui.icon_button(ui::id((&p.id, i)), b, g, if i == 1 { 18.0 } else { 14.0 }, ink).clicked {
                        match (i, mine) {
                            (0, true) => player::step(-1),
                            (1, true) => player::pause(on),
                            (2, true) => player::step(1),
                            (3, _) => player::stop(),
                            _ => player::play(&p.id, songs.clone(), 0),
                        }
                    }
                }
                if let Some(n) = &now {
                    let part = if n.length > 0.0 { (n.position / n.length) as f32 } else { 0.0 };
                    if let Some(v) = line(ui, ui::id((&p.id, "at")), rect(r.x + 18.0, r.y + 103.0, r.w - 36.0, 16.0), part, ink) {
                        player::seek(v as f64 * n.length);
                    }
                    if n.playing {
                        ui.after(0.5);
                    }
                }
                let v = rect(r.x + 8.0, r.y + 122.0, r.w - 14.0, r.h - 130.0);
                if songs.is_empty() {
                    ui.c.text("Elige una carpeta en Velvet Desktop, en Isla.", v, &Font::ui(12.0), ink.soft(), Align::Center, VAlign::Middle);
                    return;
                }
                let id = ui::id((&p.id, "list"));
                let mut s = self.pods[&p.id].scroll;
                let y0 = ui.scrolled(id, &s);
                ui.clip(v);
                for (i, f) in songs.iter().enumerate() {
                    let l = rect(v.x, v.y - y0 + i as f32 * 32.0, v.w - 8.0, 32.0);
                    if l.bottom() < v.y || l.y > v.bottom() {
                        continue;
                    }
                    let (a, h, b) = ui.pressable(ui::id((&p.id, "song", i)), l);
                    let me = now.as_ref().is_some_and(|n| n.at == i);
                    ui.c.fill(b, 9.0, ink.text.fade(0.10 * h.max(me as u8 as f32)));
                    ui.c.text(&(i + 1).to_string(), rect(b.x, b.y, 34.0, b.h), &Font::ui(11.5), if me { ink.accent } else { ink.faint() }, Align::Center, VAlign::Middle);
                    ui.c.text(&player::name(f), rect(b.x + 36.0, b.y, b.w - 44.0, b.h), &Font::ui(12.5).weight(if me { 620 } else { 400 }), ink.text, Align::Left, VAlign::Middle);
                    if a.clicked {
                        player::play(&p.id, songs.clone(), i);
                    }
                }
                ui.unclip();
                ui.scroll(id, v, songs.len() as f32 * 32.0, &mut s, ink);
                self.pods.entry(p.id.clone()).or_default().scroll = s;
            }
            "photo" => match photo(p) {
                Some(i) => {
                    let b = r.inset(8.0);
                    let a = ui.area(ui::id((&p.id, "photo")), b);
                    ui.c.cover(&i, b, 18.0, 1.0);
                    if a.clicked && let Some(f) = &p.photo {
                        apps::launch(f);
                    }
                }
                None => empty(ui, "Elige una foto en Velvet Desktop, en Isla."),
            },
            _ => {
                if p.apps.is_empty() {
                    return empty(ui, "Añade apps a este cajón en Velvet Desktop, en Isla.");
                }
                ui.c.text(title.as_deref().unwrap_or("Apps"), rect(r.x, r.y + 9.0, r.w, 22.0), &Font::ui(12.5).weight(600), ink.text.fade(0.75), Align::Center, VAlign::Middle);
                let cols = p.apps.len().min(3);
                let x0 = r.cx() - cols as f32 * 42.0;
                for (i, a) in p.apps.iter().take(Island::MAX_APPS).enumerate() {
                    let b = rect(x0 + (i % 3) as f32 * 84.0, r.y + 36.0 + (i / 3) as f32 * 84.0, 84.0, 84.0).inset(2.0);
                    let (e, h, q) = ui.pressable(ui::id((&p.id, "app", i)), b);
                    ui.c.fill(q, 16.0, ink.text.fade(0.11 * h));
                    picture(ui, rect(q.cx() - 20.0, q.y + 9.0, 40.0, 40.0), a, ink);
                    ui.c.text(a.name.as_deref().unwrap_or(""), rect(q.x + 4.0, q.bottom() - 25.0, q.w - 8.0, 17.0), &Font::ui(11.5), ink.text.fade(0.9), Align::Center, VAlign::Middle);
                    if e.clicked {
                        let t = target(&a.id);
                        self.pods.entry(p.id.clone()).or_default().open = false;
                        window::timer(0, false, move || apps::launch(&t));
                    }
                }
            }
        }
    }
}

/// On the desktop, a pointer that is nowhere has left; in the reviewing pictures nobody moves it.
fn crate_live() -> bool {
    LIVE.with(|l| l.borrow().is_some())
}

fn whatsapp() -> Option<String> {
    apps::all().iter().find(|a| a.name.eq_ignore_ascii_case("WhatsApp")).map(|a| a.path())
}

/// A file, or something of the start menu.
pub fn target(id: &str) -> String {
    if id.as_bytes().get(1) == Some(&b':') || id.starts_with("\\\\") { id.into() } else { format!("shell:AppsFolder\\{id}") }
}

fn picture(ui: &Ui, r: Rect, a: &velvet_core::island::PodApp, ink: Ink) {
    match apps::icon(&target(&a.id)) {
        Some(i) => ui.c.image(&i, r.fit(i.w, i.h), 1.0),
        None => crate::bar::letter(ui, r, a.name.as_deref().unwrap_or("?"), ink.text),
    }
}

fn photo(p: &Pod) -> Option<Image> {
    apps::thumbnail(p.photo.as_deref().filter(|f| !f.is_empty())?, 640)
}

fn cover(ui: &Ui, r: Rect, k: f32, ink: Ink) {
    match world::read(|d| d.music.cover.clone()) {
        Some(c) => ui.c.cover(&c, r, k, 1.0),
        None => {
            ui.c.fill(r, k, ink.fill());
            ui.c.icon("\u{EC4F}", r, r.h * 0.46, ink.soft());
        }
    }
}

/// The beat: a few bars from bass to treble.
fn bars(ui: &mut Ui, r: Rect, n: usize, bands: &[f32], on: bool, c: Color) {
    let w = r.w / (n as f32 * 1.7 - 0.7);
    for i in 0..n {
        let (a, b) = (i * bands.len() / (n + 2), ((i + 1) * bands.len() / (n + 2)).min(bands.len()));
        let v = if on { bands.get(a..b).map_or(0.0, |s| s.iter().copied().fold(0.0, f32::max)) } else { 0.0 };
        let v = ui.spring(ui::id(("eq", n, i, r.h as i32)), v, 0.10, 1.0).clamp(0.0, 1.0);
        let h = (r.h * (0.16 + 0.84 * v)).max(w);
        ui.c.fill(rect(r.x + i as f32 * w * 1.7, r.cy() - h / 2.0, w, h), w / 2.0, c);
    }
}

/// A thin line that shows and changes how far something is. Grows under the pointer; answers when it is let go.
fn line(ui: &mut Ui, id: ui::Id, r: Rect, v: f32, ink: Ink) -> Option<f32> {
    let a = ui.area(id, r);
    let k = ui.on(ui::id((id, "h")), a.hover || a.held);
    let at = ui.mouse.map_or(v, |(x, _)| ((x - r.x) / r.w).clamp(0.0, 1.0));
    let v = if a.held { at } else { v.clamp(0.0, 1.0) };
    let t = rect(r.x, r.cy() - 2.0 - k, r.w, 4.0 + 2.0 * k);
    ui.c.fill(t, t.h / 2.0, ink.text.fade(0.2));
    ui.c.fill(rect(t.x, t.y, (t.w * v).max(t.h), t.h), t.h / 2.0, ink.text.fade(0.75 + 0.25 * k));
    a.clicked.then_some(at)
}

/// The bottom profile of pieces that touch, hanging from the edge: round corners, and hollow ones where they meet.
/// Each piece: left, right, height, roundness.
pub fn outline(run: &[(f32, f32, f32, f32)], s: f32) -> String {
    use std::fmt::Write;
    let mut d = String::with_capacity(400);
    // A quarter turn from (x,y): first along one axis, then the other. 0.58 is a little fuller than a circle.
    let q = 0.42;
    let (x0, _, h0, k0) = run[0];
    let r = k0.min(h0 - s).max(1.0);
    let _ = write!(d, "M{} 0C{} 0 {x0} {} {x0} {s}L{x0} {}", x0 - s, x0 - s * q, s * q, h0 - r);
    let _ = write!(d, "C{x0} {} {} {h0} {} {h0}", h0 - r * q, x0 + r * q, x0 + r);
    for w in run.windows(2) {
        let ((_, x, a, ka), (_, _, b, kb)) = (w[0], w[1]);
        let gap = (b - a).abs();
        if gap < 1.0 {
            let _ = write!(d, "L{x} {b}");
        } else if b > a {
            // Into a taller one: hollow, then round.
            let f = (gap / 2.0).min(SHOULDER);
            let r = kb.min(gap - f);
            let _ = write!(d, "L{} {a}C{} {a} {x} {} {x} {}L{x} {}C{x} {} {} {b} {} {b}", x - f, x - f * q, a + f * q, a + f, b - r, b - r * q, x + r * q, x + r);
        } else {
            let f = (gap / 2.0).min(SHOULDER);
            let r = ka.min(gap - f);
            let _ = write!(d, "L{} {a}C{} {a} {x} {} {x} {}L{x} {}C{x} {} {} {b} {} {b}", x - r, x - r * q, a - r * q, a - r, b + f, b + f * q, x + f * q, x + f);
        }
    }
    let (_, x1, h1, k1) = run[run.len() - 1];
    let r = k1.min(h1 - s).max(1.0);
    let _ = write!(d, "L{} {h1}C{} {h1} {x1} {} {x1} {}L{x1} {s}C{x1} {} {} 0 {} 0Z", x1 - r, x1 - r * q, h1 - r * q, h1 - r, s * q, x1 + s * q, x1 + s);
    d
}

// ---------- On the desktop ----------

struct Host(View_);

const LOW: f32 = 62.0;
const TALL: f32 = 560.0;

impl View for Host {
    fn paint(&mut self, ui: &mut Ui, win: &Window) {
        if self.0.cfg.theme == "cristal" {
            skin::behind(ui, win);
        }
        self.0.draw(ui);
        // The window is only as tall as it has to: it grows before anything opens and shrinks when all is still.
        let big = self.0.state.size().1 > BAR + 14.0 || self.0.pods.values().any(|p| p.open);
        if big != self.0.tall && (big || !ui.is_animating()) {
            self.0.tall = big;
            let r = win.rect();
            win.set_rect(Rect { h: (if big { TALL } else { LOW } * win.scale()).round(), ..r });
            ui.animate();
        }
    }

    fn message(&mut self, _: &Window, msg: u32, _: WPARAM, _: LPARAM) -> Option<isize> {
        if msg == WM_RBUTTONUP {
            window::timer(0, false, menu);
        }
        None
    }

    fn close(&mut self, _: &Window) -> bool {
        false
    }
}

fn with(f: impl FnOnce(&mut View_)) {
    let w = LIVE.with(|l| l.borrow().as_ref().map(|l| l.win.clone()));
    if let Some(w) = w {
        w.with_view(|v| {
            // The only view of this window.
            let v = unsafe { &mut *(v as *mut dyn View as *mut Host) };
            f(&mut v.0);
        });
        w.redraw();
    }
}

fn menu() {
    let mut p = windows::Win32::Foundation::POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    let cfg = Island::load();
    let theme = |id: &'static str, name: &str| {
        popup::Entry::check(name, cfg.theme == id, move || {
            let mut c = Island::load();
            c.theme = id.into();
            c.save();
            world::notify(Topic::Config);
        })
    };
    let mut v = vec![popup::Entry::item("\u{E70E}", "Ocultar la isla", || with(|v| v.hide(true)))];
    let joined = cfg.joined;
    v.push(popup::Entry::check("Cajones pegados a la isla", joined, move || {
        let mut c = Island::load();
        c.joined = !joined;
        c.save();
        world::notify(Topic::Config);
    }));
    v.push(popup::Entry::Line);
    v.extend(THEMES.iter().map(|t| theme(t.0, t.1)));
    v.push(popup::Entry::Line);
    v.push(popup::Entry::item("\u{E713}", "Ajustes de la isla", || crate::open_app("island")));
    popup::menu(popup::Place { anchor: rect(p.x as f32, p.y as f32, 1.0, 1.0), edge: 1, gap: 6.0 }, Skin::glass(0.8, None), v);
}

pub fn start() {
    apply();
    world::on(Topic::Config, apply);
    world::on(Topic::Music, || {
        let on = world::read(|d| d.music.playing);
        world::need(Topic::Bands, "isla", on && LIVE.with(|l| l.borrow().is_some()));
        redraw();
    });
    world::on(Topic::Bands, || {
        // 24 a second is plenty for a few little bars.
        thread_local!(static AT: Cell<Option<Instant>> = const { Cell::new(None) });
        if AT.with(|a| a.get()).is_none_or(|t| t.elapsed().as_millis() > 40) {
            AT.with(|a| a.set(Some(Instant::now())));
            redraw();
        }
    });
    world::on(Topic::Volume, sound_or_power);
    world::on(Topic::Status, sound_or_power);
    world::on(Topic::Windows, windows_changed);
    player::on_change(redraw);
}

pub fn stop() {
    player::stop();
    notes::listen("isla", false, |_| ());
    if let Some(l) = LIVE.with(|l| l.borrow_mut().take()) {
        l.win.destroy();
    }
}

fn redraw() {
    LIVE.with(|l| {
        if let Some(l) = &*l.borrow() {
            l.win.redraw();
        }
    });
}

fn sound_or_power() {
    let now = world::read(|d| (d.pc.volume, d.pc.muted, d.pc.charging));
    let was = LAST.replace(now);
    if was.0 < 0.0 {
        return;
    }
    if now.2 != was.2 {
        let b = world::read(|d| d.pc.battery);
        if let Some(b) = b {
            with(|v| v.osd(Osd::Charge(b, now.2)));
        }
    } else if (now.0, now.1) != (was.0, was.1) && !crate::extra::has(crate::extra::OSD) {
        with(|v| v.osd(Osd::Volume(now.0, now.1)));
    }
}

/// Films and games: out of the way unless the person wants it, and never over a screen capture.
fn windows_changed() {
    let Some((win, mon)) = LIVE.with(|l| l.borrow().as_ref().map(|l| (l.win.clone(), l.monitor))) else { return };
    let full = tasks::fullscreen() == Some(mon);
    let keep = Island::load().keep_on_fullscreen;
    let on_top = unsafe { GetWindowLongW(GetForegroundWindow(), GWL_EXSTYLE) } as u32 & WS_EX_TOPMOST.0 != 0;
    let hide = full && (!keep || on_top);
    if hide == win.is_shown() {
        if hide { win.hide() } else { win.show(false) }
    }
}

fn apply() {
    let cfg = Island::load();
    if !cfg.enabled {
        return stop();
    }
    let Some(m) = monitors::all().into_iter().find(|m| m.primary) else { return };
    // With the taskbar up there, it hangs from the bar.
    let y = m.rect.y + crate::bar::top();
    if let Some(w) = LIVE.with(|l| l.borrow().as_ref().map(|l| l.win.clone())) {
        if w.rect().y != y {
            w.set_rect(Rect { y, ..w.rect() });
        }
    } else {
        let r = rect(m.rect.x, y, m.rect.w, (LOW * m.scale).round());
        let kind = Kind::Overlay { topmost: true, activate: false, click_through: false };
        match Window::new(&crate::gpu(), "Isla de Velvet", kind, r, Box::new(Host(View_::new(cfg.clone())))) {
            Ok(win) => {
                player::attach(win.hwnd);
                if crate::desk::DETACHED.load(std::sync::atomic::Ordering::Relaxed) { win.render(); } else { win.show(false) }
                LIVE.with(|l| *l.borrow_mut() = Some(Live { win, monitor: m.handle }));
            }
            Err(e) => return crate::log(&format!("isla: {e}")),
        }
    }
    // Above the top bar of a whole desktop that was switched on later, or the clicks would go to the bar.
    if let Some(w) = LIVE.with(|l| l.borrow().as_ref().map(|l| l.win.clone())) {
        unsafe {
            let _ = SetWindowPos(w.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }
    with(|v| v.cfg = cfg.clone());
    for p in cfg.pods.iter().filter(|p| p.kind == "music") {
        if let Some(f) = p.folder.clone().filter(|f| !f.is_empty()) {
            let id = p.id.clone();
            crate::sys::spawn(move || {
                let s = player::songs_in(f.as_ref());
                window::post(move || with(|v| v.set_songs(&id, s)));
            });
        }
    }
    let live = !crate::desk::DETACHED.load(std::sync::atomic::Ordering::Relaxed);
    notes::listen("isla", live && cfg.notifications_mode != "windows", |n| {
        // They already have their own place.
        if crate::extra::cfg(velvet_core::mods::TOASTS).is_some() {
            return;
        }
        let icon = n.icon.and_then(|p| Image::from_pixels(&crate::gpu(), &p).ok());
        with(|v| v.toast(Toast { app: n.app, id: n.id, title: n.title, body: n.body, icon }));
    });
}

#[test]
fn the_outline_is_closed_and_finite() {
    let d = outline(&[(0.0, 44.0, 34.0, 17.0), (44.0, 260.0, 168.0, 36.0), (260.0, 304.0, 34.0, 17.0)], 14.0);
    assert!(d.starts_with("M-14 0") && d.ends_with('Z') && !d.contains("NaN") && !d.contains("inf"), "{d}");
}
