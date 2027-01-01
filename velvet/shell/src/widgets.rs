//! Widgets on the desktop: one window each, over the wallpaper and the icons and under every program.
use crate::monitors::{self, Monitor};
use crate::popup::{self, Entry, Place};
use crate::skin::Skin;
use crate::sys::music;
use crate::sys::user::{self, Power};
use crate::world::{self, Topic};
use crate::{apps, walls, wins};
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use velvet_art::widgets::{self as art, Act, Design, Field, Need};
use velvet_core::widgets::{self as store, Placed};
use velvet_gfx::window::{self, Kind, View, Window};
use velvet_gfx::{Color, Rect, Ui, rect, ui};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::Media::Audio::{PlaySoundW, SND_ALIAS, SND_ASYNC};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::w;

/// Room around the drawing for its shadow and its handle.
const PAD: f32 = 20.0;
pub const SCALE: (f32, f32) = (0.3, 4.0);

struct Live {
    uid: u64,
    win: Rc<Window>,
}

thread_local! {
    static PLACED: RefCell<Vec<Placed>> = Default::default();
    static LIVE: RefCell<Vec<Live>> = Default::default();
    static SAVE: Cell<Option<u64>> = const { Cell::new(None) };
    /// The desktop is in front (Win+D): widgets go up with it.
    static UP: Cell<bool> = const { Cell::new(false) };
}

pub fn all() -> Vec<Placed> {
    PLACED.with(|p| p.borrow().clone())
}

pub fn get(uid: u64) -> Option<Placed> {
    PLACED.with(|p| p.borrow().iter().find(|p| p.uid == uid).cloned())
}

fn window_of(uid: u64) -> Option<Rc<Window>> {
    LIVE.with(|l| l.borrow().iter().find(|l| l.uid == uid).map(|l| l.win.clone()))
}

fn cursor() -> (f32, f32) {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    (p.x as f32, p.y as f32)
}

/// Its window on the screen: the drawing at its size, turned, with room around.
fn spot(p: &Placed, d: &Design, m: &Monitor) -> Rect {
    let k = m.scale * p.scale;
    let (w, h) = (d.size.0 * k, d.size.1 * k);
    let (s, c) = p.rotation.to_radians().sin_cos();
    let (bw, bh) = (w * c.abs() + h * s.abs() + 2.0 * PAD * m.scale, w * s.abs() + h * c.abs() + 2.0 * PAD * m.scale);
    let (cx, cy) = (m.rect.x + p.x * m.rect.w, m.rect.y + p.y * m.rect.h);
    rect((cx - bw / 2.0).round(), (cy - bh / 2.0).round(), bw.round(), bh.round())
}

fn monitor(list: &[Monitor], p: &Placed) -> Option<Monitor> {
    list.get(p.monitor).or(list.first()).cloned()
}

// ---------- The window ----------

struct Drag {
    from: (f32, f32),
    rect: Rect,
    scale: f32,
    /// By the corner: makes it bigger or smaller.
    corner: bool,
    moved: bool,
}

struct WidgetView {
    uid: u64,
    drag: Option<Drag>,
    /// How bright the wallpaper is behind.
    behind: f32,
}

impl View for WidgetView {
    fn paint(&mut self, ui: &mut Ui, win: &Window) {
        let Some(p) = get(self.uid) else { return };
        let Some(d) = art::find(&p.id) else { return };
        let r = win.rect();
        if let Some((b, m)) = walls::backdrop_at(r.cx(), r.cy()) {
            let now = b.brightness(r.inset(PAD * win.scale()).shift(-m.x, -m.y));
            // Moving wallpapers must not make it change colour all the time.
            if (now - self.behind).abs() > 0.09 {
                self.behind = now;
            }
        }
        let s = win.scale();
        let (cx, cy) = (r.w / s / 2.0, r.h / s / 2.0);
        let (w, h) = d.size;
        let (sin, cos) = p.rotation.to_radians().sin_cos();
        let k = 1.0 / p.scale;
        // From the window to the drawing: the other way round of what the canvas does below.
        let (a, b) = (cos * k, sin * k);
        ui.lens = Some([a, b, w / 2.0 - a * cx - b * cy, -b, a, h / 2.0 + b * cx - a * cy]);
        let box_w = (w * cos.abs() + h * sin.abs()) * p.scale;
        let box_h = (w * sin.abs() + h * cos.abs()) * p.scale;
        ui.shapes.push((rect(cx - box_w / 2.0, cy - box_h / 2.0, box_w, box_h).inset(-10.0), 0.0));
        let c = cursor();
        let (dx, dy) = ((c.0 - r.cx()) / s * k, (c.1 - r.cy()) / s * k);
        let look = (dx * cos + dy * sin, dy * cos - dx * sin);
        let data = world::data();
        ui.c.translate(cx, cy);
        ui.c.rotate(p.rotation, 0.0, 0.0);
        ui.c.zoom(p.scale, 0.0, 0.0);
        ui.c.translate(-w / 2.0, -h / 2.0);
        let over = ui.mouse.is_some() || self.drag.is_some();
        let picture = |path: &str, size: u32| if size == 0 { apps::icon(path) } else { apps::thumbnail(path, size) };
        let acts = art::paint(d, ui, &data, &p, self.behind, look, &picture);
        if !p.locked {
            // After a moment under the pointer, its limits and the corner that changes its size.
            let g = ui.spring(ui::id("grip"), over as u8 as f32, if over { 0.5 } else { 0.2 }, 1.0);
            let g = ((g - 0.6) / 0.4).clamp(0.0, 1.0);
            if g > 0.0 {
                let ink = if self.behind > 0.62 { Color::BLACK } else { Color::WHITE };
                let b = rect(0.0, 0.0, w, h).inset(-4.0 * k);
                ui.c.stroke(b, 12.0 * k, 1.2 * k, ink.a(0.34 * g));
                ui.c.circle(b.right() - 3.0 * k, b.bottom() - 3.0 * k, 7.5 * k, Color::BLACK.a(0.25 * g));
                ui.c.circle(b.right() - 3.0 * k, b.bottom() - 3.0 * k, 6.5 * k, Color::WHITE.a(g));
            }
        }
        for _ in 0..4 {
            ui.c.pop();
        }
        for a in acts {
            let uid = self.uid;
            window::timer(0, false, move || run(uid, &a));
        }
    }

    fn message(&mut self, win: &Window, msg: u32, w: WPARAM, _: LPARAM) -> Option<isize> {
        let uid = self.uid;
        match msg {
            WM_LBUTTONDOWN => {
                let p = get(uid)?;
                if !p.locked {
                    let (c, r) = (cursor(), win.rect());
                    let s = win.scale();
                    // The corner, turned with it.
                    let d = art::find(&p.id)?;
                    let (sin, cos) = p.rotation.to_radians().sin_cos();
                    let (hw, hh) = (d.size.0 * p.scale * s / 2.0, d.size.1 * p.scale * s / 2.0);
                    let (gx, gy) = (r.cx() + hw * cos - hh * sin, r.cy() + hw * sin + hh * cos);
                    let corner = (c.0 - gx).hypot(c.1 - gy) < 16.0 * s;
                    self.drag = Some(Drag { from: c, rect: r, scale: p.scale, corner, moved: false });
                }
                None
            }
            WM_MOUSEMOVE => {
                let g = self.drag.as_mut()?;
                if w.0 & 1 == 0 {
                    self.drag = None;
                    return None;
                }
                let c = cursor();
                let (dx, dy) = (c.0 - g.from.0, c.1 - g.from.1);
                if !g.moved && dx.hypot(dy) > 5.0 * win.scale() {
                    g.moved = true;
                    if let Ok(mut ui) = win.ui.try_borrow_mut() {
                        ui.cancel();
                    }
                }
                if !g.moved {
                    return None;
                }
                let r = g.rect;
                if g.corner {
                    let far = |p: (f32, f32)| (p.0 - r.cx()).hypot(p.1 - r.cy()).max(1.0);
                    let k = g.scale * far(c) / far(g.from);
                    change(uid, |p| p.scale = k.clamp(SCALE.0, SCALE.1));
                } else {
                    win.set_rect(snap(r.shift(dx, dy), PAD * win.scale(), 9.0 * win.scale()));
                }
                win.redraw();
                Some(0)
            }
            WM_LBUTTONUP => {
                let g = self.drag.take().filter(|g| g.moved)?;
                unsafe {
                    let _ = ReleaseCapture();
                }
                if !g.corner {
                    let r = win.rect();
                    let list = monitors::all();
                    if let Some(i) = list.iter().position(|m| m.rect.contains(r.cx(), r.cy())).or(Some(0))
                        && let Some(m) = list.get(i)
                    {
                        let (x, y) = ((r.cx() - m.rect.x) / m.rect.w, (r.cy() - m.rect.y) / m.rect.h);
                        change(uid, |p| (p.monitor, p.x, p.y) = (i, x.clamp(0.0, 1.0), y.clamp(0.0, 1.0)));
                    }
                }
                win.redraw();
                Some(0)
            }
            WM_RBUTTONUP => {
                window::timer(0, false, move || menu(uid));
                None
            }
            WM_MOUSEWHEEL => {
                let n = ((w.0 >> 16) & 0xFFFF) as i16 as f32 / 120.0;
                let on = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0;
                if get(uid)?.locked {
                    None
                } else if on(VK_CONTROL) {
                    change(uid, |p| p.scale = (p.scale * 1.06f32.powf(n)).clamp(SCALE.0, SCALE.1));
                    Some(0)
                } else if on(VK_SHIFT) {
                    change(uid, |p| p.rotation = turn(p.rotation + 3.0 * n));
                    Some(0)
                } else {
                    None
                }
            }
            _ => None,
        }
    }
}

/// -180..180
fn turn(a: f32) -> f32 {
    (a + 180.0).rem_euclid(360.0) - 180.0
}

/// Sticks to the middle of the screen and to a margin from its edges.
fn snap(r: Rect, pad: f32, near: f32) -> Rect {
    let Some(m) = monitors::all().into_iter().find(|m| m.rect.contains(r.cx(), r.cy())) else { return r };
    let gap = 28.0 * m.scale - pad;
    let stick = |v: f32, len: f32, from: f32, full: f32| {
        [from + (full - len) / 2.0, from + gap, from + full - len - gap].into_iter().find(|t| (t - v).abs() < near).unwrap_or(v)
    };
    Rect { x: stick(r.x, r.w, m.rect.x, m.rect.w), y: stick(r.y, r.h, m.work.y, m.work.h), ..r }
}

fn run(uid: u64, a: &Act) {
    match a {
        Act::Set(k, v) => change(uid, |p| {
            if v.is_empty() { p.options.remove(*k) } else { p.options.insert(k.to_string(), v.clone()) };
        }),
        Act::PlayPause => music::send(music::Cmd::Toggle),
        Act::Next => music::send(music::Cmd::Next),
        Act::Previous => music::send(music::Cmd::Previous),
        Act::Open(p) => apps::launch(p),
        Act::Search => crate::start::toggle(),
        Act::Lock => user::power(Power::Lock),
        Act::Sleep => user::power(Power::Sleep),
        Act::Restart => user::power(Power::Restart),
        Act::Off => user::power(Power::Off),
        Act::Bin => crate::open("shell:RecycleBinFolder"),
        Act::Edit => crate::widget_editor::open(uid),
    }
}

fn menu(uid: u64) {
    let (Some(p), Some(w)) = (get(uid), window_of(uid)) else { return };
    let name = art::find(&p.id).map_or("", |d| d.name);
    let (c, s) = (cursor(), w.scale());
    let size = |k: f32| move || change(uid, |p| p.scale = k);
    let v = vec![
        Entry::Title(name.into(), None),
        Entry::item("\u{E771}", "Personalizar", move || crate::widget_editor::open(uid)),
        Entry::Line,
        Entry::check("Pequeño", p.scale < 0.85, size(0.7)),
        Entry::check("Mediano", (0.85..1.2).contains(&p.scale), size(1.0)),
        Entry::check("Grande", p.scale >= 1.2, size(1.45)),
        Entry::Line,
        Entry::item(if p.locked { "\u{E785}" } else { "\u{E72E}" }, if p.locked { "Soltar" } else { "Fijar en su sitio" }, move || change(uid, |p| p.locked = !p.locked)),
        Entry::item("\u{E8C8}", "Duplicar", move || {
            if let Some(mut p) = get(uid) {
                (p.x, p.y) = ((p.x + 0.03).min(0.95), (p.y + 0.05).min(0.95));
                put(p);
            }
        }),
        Entry::item("\u{E74D}", "Quitar", move || remove(uid)),
        Entry::Line,
        Entry::item("\u{E710}", "Más widgets", || crate::open_app("widgets")),
    ];
    popup::menu(Place { anchor: rect(c.0, c.1, 1.0, 1.0), edge: 1, gap: 4.0 / s }, Skin::glass(0.8, None), v);
}

// ---------- Changes ----------

/// Changes one, on screen at once and on disk a moment later.
pub fn change(uid: u64, f: impl FnOnce(&mut Placed)) {
    PLACED.with(|v| {
        if let Some(p) = v.borrow_mut().iter_mut().find(|p| p.uid == uid) {
            f(p);
        }
    });
    if let Some(w) = window_of(uid) {
        settle(uid, &w, &monitors::all());
        w.redraw();
    }
    save();
}

fn save() {
    let id = window::timer(400, false, || {
        SAVE.with(|s| s.set(None));
        store::save(&all());
    });
    if let Some(old) = SAVE.with(|s| s.replace(Some(id))) {
        window::stop_timer(old);
    }
}

pub fn remove(uid: u64) {
    crate::widget_editor::close();
    PLACED.with(|p| p.borrow_mut().retain(|p| p.uid != uid));
    LIVE.with(|l| {
        l.borrow_mut().retain(|l| {
            if l.uid == uid {
                l.win.leave((0.0, 0.0), 0.92, 0.22);
            }
            l.uid != uid
        })
    });
    save();
    needs();
}

/// Puts one on the desktop and returns its number.
pub fn put(mut p: Placed) -> u64 {
    PLACED.with(|v| {
        let mut v = v.borrow_mut();
        p.uid = store::next_uid(&v);
        v.push(p.clone());
    });
    show(&p);
    order();
    save();
    needs();
    p.uid
}

/// A new one of that design where there is room.
pub fn add(id: &str) -> Option<u64> {
    let d = art::find(id)?;
    let list = monitors::all();
    let m = list.first()?;
    let taken: Vec<Rect> = all().iter().filter(|p| p.monitor == 0).filter_map(|p| Some(spot(p, art::find(&p.id)?, m))).collect();
    let mut p = Placed { id: id.into(), ..Default::default() };
    let free = |p: &Placed| {
        let r = spot(p, d, m);
        let a = m.work;
        r.x >= a.x && r.y >= a.y && r.right() <= a.right() && r.bottom() <= a.bottom() && !taken.iter().any(|t| t.intersects(&r))
    };
    // From the middle outwards.
    let mut spots: Vec<(f32, f32)> = (2..=18).flat_map(|x| (2..=18).map(move |y| (x as f32 / 20.0, y as f32 / 20.0))).collect();
    spots.sort_by(|a, b| (a.0 - 0.5).hypot(a.1 - 0.5).total_cmp(&(b.0 - 0.5).hypot(b.1 - 0.5)));
    if let Some((x, y)) = spots.into_iter().find(|(x, y)| free(&Placed { x: *x, y: *y, ..p.clone() })) {
        (p.x, p.y) = (x, y);
    }
    Some(put(p))
}

// ---------- Windows ----------

fn show(p: &Placed) {
    let Some(d) = art::find(&p.id) else { return };
    let Some(m) = monitor(&monitors::all(), p) else { return };
    let kind = Kind::Overlay { topmost: false, activate: false, click_through: false };
    let view = Box::new(WidgetView { uid: p.uid, drag: None, behind: 0.3 });
    match Window::new(&crate::gpu(), "Widget de Velvet Desktop", kind, spot(p, d, &m), view) {
        Ok(win) => {
            LIVE.with(|l| l.borrow_mut().push(Live { uid: p.uid, win: win.clone() }));
            // Before it is seen: a new window starts over everything.
            place(&win, HWND_BOTTOM);
            win.show(false);
            win.set_opacity(p.opacity);
            win.enter((0.0, 10.0), 0.95, 0.5);
            let (h, o) = (win.hwnd.0 as isize, p.opacity);
            // The entrance ends fully opaque.
            window::timer(520, false, move || LIVE.with(|l| l.borrow().iter().filter(|l| l.win.hwnd.0 as isize == h).for_each(|l| l.win.set_opacity(o))));
        }
        Err(e) => crate::log(&format!("widget {}: {}", p.id, e.message())),
    }
}

fn settle(uid: u64, w: &Window, list: &[Monitor]) {
    let Some(p) = get(uid) else { return };
    let (Some(d), Some(m)) = (art::find(&p.id), monitor(list, &p)) else { return };
    let want = spot(&p, d, &m);
    if want != w.rect() {
        w.set_rect(want);
        w.redraw();
    }
    w.set_opacity(p.opacity);
}

fn place(w: &Window, after: HWND) {
    unsafe {
        let _ = SetWindowPos(w.hwnd, Some(after), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
    }
}

/// The desktop, when it is what is seen: in front, or behind one of our menus and over the programs.
fn desk() -> Option<HWND> {
    let is = |h: &HWND| matches!(wins::class_of(*h).as_str(), "Progman" | "WorkerW");
    let front = unsafe { GetForegroundWindow() };
    if is(&front) {
        return Some(front);
    }
    if wins::pid_of(front) != std::process::id() {
        return None;
    }
    let programs = wins::visible();
    wins::all().into_iter().find(|h| programs.contains(h) || (is(h) && unsafe { IsWindowVisible(*h) }.as_bool())).filter(is)
}

/// Under every program and right over the desktop, which Win+D brings to the front.
fn order() {
    let desk = desk();
    UP.set(desk.is_some());
    LIVE.with(|l| {
        let l = l.borrow();
        let mut after = HWND_BOTTOM;
        if let Some(mut h) = desk {
            // Behind whatever is over the desktop: a program in sight does not go under the widgets.
            after = loop {
                match unsafe { GetWindow(h, GW_HWNDPREV) } {
                    Ok(p) if !p.is_invalid() && l.iter().any(|l| l.win.hwnd == p) => h = p,
                    Ok(p) if !p.is_invalid() => break p,
                    _ => break HWND_TOP,
                }
            };
        }
        l.iter().for_each(|l| place(&l.win, after));
    });
}

/// The ones a program covers stop painting, and nobody measures anything for them.
fn look() {
    // Shown again after Win+D or another program hid them, and in place after a change of screen.
    let desk = desk();
    // Win+D may lift the desktop a second time, after they were put over it.
    let under = |d: HWND| {
        let all = wins::all();
        let at = |h: HWND| all.iter().position(|x| *x == h);
        LIVE.with(|l| l.borrow().iter().any(|l| at(l.win.hwnd) > at(d)))
    };
    if desk.is_some() != UP.get() || desk.is_some_and(under) {
        order();
    }
    let covers: Vec<Rect> = wins::visible().iter().map(|h| wins::frame(*h)).collect();
    let locked = crate::rules::is_locked();
    let list = monitors::all();
    let live: Vec<(u64, Rc<Window>)> = LIVE.with(|l| l.borrow().iter().map(|l| (l.uid, l.win.clone())).collect());
    for (uid, w) in &live {
        let r = w.rect().inset(PAD * w.scale() * 0.8);
        w.rest(locked || covers.iter().any(|c| c.x <= r.x && c.y <= r.y && c.right() >= r.right() && c.bottom() >= r.bottom()));
        let held = unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) } < 0;
        if !held && !w.is_resting() {
            settle(*uid, w, &list);
        }
    }
    needs();
    ring();
}

/// A concentration time that ended, even with the widget covered.
fn ring() {
    let c = world::clock();
    let now = c.epoch_day() as f64 * 86400.0 + c.seconds() as f64;
    let done: Vec<u64> = PLACED.with(|p| p.borrow().iter().filter(|p| p.id == "note.focus" && p.opt("until").parse::<f64>().is_ok_and(|u| u <= now)).map(|p| p.uid).collect());
    for uid in done {
        change(uid, |p| {
            p.options.remove("until");
            p.options.remove("left");
        });
        unsafe {
            let _ = PlaySoundW(w!("Notification.Reminder"), None, SND_ALIAS | SND_ASYNC);
        }
        crate::small::note("\u{E823}", "Terminó el tiempo de concentración");
    }
}

fn needs() {
    let shown: Vec<&Design> = LIVE.with(|l| l.borrow().iter().filter(|l| !l.win.is_resting()).filter_map(|l| art::find(&get(l.uid)?.id)).collect());
    let want = |n: Need| shown.iter().any(|d| d.needs.contains(&n));
    for (t, n) in [(Topic::Music, Need::Music), (Topic::Bands, Need::Bands), (Topic::Pc, Need::Pc), (Topic::Weather, Need::Weather), (Topic::Status, Need::Battery)] {
        world::need(t, "widgets", want(n));
    }
    crate::desktop::watch_bin(want(Need::Bin));
}

fn redraw(f: impl Fn(&Design) -> bool) {
    LIVE.with(|l| {
        for l in l.borrow().iter() {
            if get(l.uid).and_then(|p| art::find(&p.id)).is_some_and(&f) {
                l.win.redraw();
            }
        }
    });
}

pub fn start() {
    let list = if velvet_core::data_dir().join(store::FILE).exists() { store::load() } else { import() };
    PLACED.with(|p| *p.borrow_mut() = list);
    world::update(Topic::Status, |d| d.pc.user = user::name().into());
    for p in all() {
        show(&p);
    }
    order();
    look();
    for (t, n) in [(Topic::Music, Need::Music), (Topic::Bands, Need::Bands), (Topic::Pc, Need::Pc), (Topic::Weather, Need::Weather), (Topic::Status, Need::Battery)] {
        world::on(t, move || redraw(|d| d.needs.contains(&n)));
    }
    world::on(Topic::Windows, || {
        order();
        look();
        // Icons and photographs arrive with this notice.
        redraw(|d| d.opts.iter().any(|o| matches!(o.field, Field::Apps | Field::Photos(_))));
    });
    if let Some(w) = walls::get() {
        w.on_backdrop(|| redraw(|_| true));
    }
    window::timer(1000, true, look);
}

pub fn stop() {
    if SAVE.with(|s| s.take()).is_some() {
        store::save(&all());
    }
    LIVE.with(|l| l.borrow_mut().drain(..).for_each(|l| l.win.destroy()));
}

/// The bin was filled or emptied.
pub fn bin_changed() {
    redraw(|d| d.needs.contains(&Need::Bin));
}

// ---------- From 1.x ----------

/// The active widgets of 1.x, each as the new design that takes its place.
fn import() -> Vec<Placed> {
    let old: Vec<Value> = velvet_core::load("desktop_widgets.json");
    let list = monitors::all();
    let Some(m) = list.first() else { return vec![] };
    let v = translate(&old, m.rect.w / m.scale, m.rect.h / m.scale);
    if !v.is_empty() {
        store::save(&v);
    }
    v
}

fn translate(old: &[Value], w: f32, h: f32) -> Vec<Placed> {
    let mut out: Vec<Placed> = vec![];
    for o in old.iter().filter(|o| o["IsActive"] == true) {
        let Some(d) = art::from_old(o["Id"].as_str().unwrap_or("")).and_then(art::find) else { continue };
        let num = |k: &str, d: f64| o[k].as_f64().unwrap_or(d) as f32;
        let scale = num("Scale", 1.0).clamp(SCALE.0, SCALE.1);
        let (hw, hh) = (d.size.0 * scale / 2.0, d.size.1 * scale / 2.0);
        // Whole on the screen: the new designs have other sizes.
        let x = (num("PosX", 0.0) + hw).min(w - hw - 8.0).max(hw + 8.0) / w;
        let y = (num("PosY", 0.0) + hh).min(h - hh - 56.0).max(hh + 8.0) / h;
        // Its ink was chosen by hand for one wallpaper; now it follows whatever is behind.
        let mut p = Placed { uid: out.len() as u64 + 1, id: d.id.into(), x, y, scale, opacity: num("Opacity", 1.0).clamp(0.1, 1.0), rotation: turn(num("Rotation", 0.0)), locked: o["IsLocked"] == true, ..Default::default() };
        if let Some(a) = o["AccentColor"].as_str().filter(|a| !a.eq_ignore_ascii_case("#FFFFFF")) {
            p.options.insert("accent".into(), a.into());
        }
        if o["Is24Hour"] == false {
            p.options.insert("h24".into(), "no".into());
        }
        let apps: Vec<&str> = o["FolderApps"].as_array().map(|v| v.iter().filter_map(|a| a["ExePath"].as_str()).filter(|a| !a.is_empty()).collect()).unwrap_or_default();
        if d.id == "pc.apps" && !apps.is_empty() {
            p.options.insert("apps".into(), apps.join("\n"));
        }
        // The new designs have other sizes: the ones that would touch go one above the other.
        let area = |p: &Placed| {
            let d = art::find(&p.id).map_or((0.0, 0.0), |d| d.size);
            rect(p.x * w - d.0 * p.scale / 2.0, p.y * h - d.1 * p.scale / 2.0, d.0 * p.scale, d.1 * p.scale)
        };
        for _ in 0..out.len() {
            let Some(q) = out.iter().map(area).find(|q| q.intersects(&area(&p))) else { break };
            p.y = (q.y - 14.0 - hh) / h;
            if p.y * h < hh + 8.0 {
                (p.x, p.y) = ((q.right() + 14.0 + hw).min(w - hw - 8.0) / w, q.cy() / h);
            }
        }
        out.push(p);
    }
    out
}

#[test]
fn old_widgets_come_along() {
    let old = vec![
        json!({ "Id": "wallpaperly.widget.quote", "IsActive": true, "PosX": 20, "PosY": 750, "AccentColor": "#FFFFFF", "VisualTheme": "Tinta oscura (fondos claros)" }),
        json!({ "Id": "wallpaperly.widget.tategaki", "IsActive": true, "PosX": 1311, "PosY": 54, "AccentColor": "#D23B2E" }),
        json!({ "Id": "wallpaperly.widget.powermini", "IsActive": true, "PosX": 16, "PosY": 629 }),
        json!({ "Id": "wallpaperly.widget.clock", "IsActive": false }),
        json!({ "Id": "wallpaperly.widget.x-crypto", "IsActive": true }),
    ];
    let v = translate(&old, 1536.0, 864.0);
    assert_eq!(v.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), ["note.quote", "date.tategaki", "pc.power"]);
    assert_eq!((v[0].color.as_str(), v[1].opt("accent"), v[0].uid, v[1].uid), ("", "#D23B2E", 1, 2));
    let boxes: Vec<Rect> = v.iter().map(|p| (p, art::find(&p.id).unwrap().size)).map(|(p, d)| rect(p.x * 1536.0 - d.0 / 2.0, p.y * 864.0 - d.1 / 2.0, d.0, d.1)).collect();
    assert!((0..3).all(|i| (0..i).all(|j| !boxes[i].intersects(&boxes[j]))), "{boxes:?}");
    for p in &v {
        let d = art::find(&p.id).unwrap();
        assert!(p.x * 1536.0 + d.size.0 / 2.0 <= 1536.0 && p.y * 864.0 + d.size.1 / 2.0 <= 864.0, "{}", p.id);
    }
}

#[test]
fn pointer_and_drawing_agree() {
    assert_eq!((turn(190.0), turn(-181.0), turn(30.0)), (-170.0, 179.0, 30.0));
}

// ---------- Orders ----------

/// From the app window.
pub fn handle(v: &Value) -> Value {
    let uid = v["uid"].as_u64().unwrap_or(0);
    match v["do"].as_str().unwrap_or("") {
        "widget-add" => return json!({ "ok": true, "uid": add(v["id"].as_str().unwrap_or("")) }),
        "widget-remove" => remove(uid),
        // A whole new set, or the one there was before.
        "widgets-set" => {
            for p in all() {
                remove(p.uid);
            }
            for p in serde_json::from_value::<Vec<Placed>>(v["list"].clone()).unwrap_or_default() {
                put(p);
            }
        }
        "widget-edit" => crate::widget_editor::open(uid),
        _ => return json!({ "widgets": all() }),
    }
    json!({ "ok": true })
}

