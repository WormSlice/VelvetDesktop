//! The tools: a window switcher, zones, the clipboard, captures, notices... Each one is a mod, off until it is asked for.
//! The keyboard and the mouse are heard from the thread of `keys`, which only notes things down.
pub mod clip;
pub mod cursors;
pub mod deskmenu;
pub mod dim;
pub mod hud;
pub mod shot;
pub mod switcher;
pub mod timer;
pub mod toasts;
pub mod zones;

use crate::keys;
use crate::popup::{self, Panel, Place};
use crate::skin::Skin;
use crate::tasks::OWN;
use crate::world::{self, Topic};
use crate::{monitors, wins};
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use velvet_core::mods::{self, Mod};
use velvet_gfx::window::{self, post};
use velvet_gfx::{Rect, Ui, rect};
use windows::Win32::Foundation::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const SWITCH: u32 = 1;
pub const CLIP: u32 = 2;
pub const ZONES: u32 = 4;
pub const CORNERS: u32 = 8;
pub const OSD: u32 = 16;
pub const MENU: u32 = 32;
pub const ICONS: u32 = 64;
pub const SHOT: u32 = 128;
/// Win+Shift+S too.
pub const SHOT_WIN: u32 = 256;
pub const MOVE: u32 = 512;
pub const KEYS: u32 = 1024;

static ON: AtomicU32 = AtomicU32::new(0);
/// A game or a film has the screen: the shortcuts are Windows' again.
static FULL: AtomicBool = AtomicBool::new(false);

thread_local! {
    static CFG: RefCell<Vec<Mod>> = const { RefCell::new(vec![]) };
}

pub fn has(bit: u32) -> bool {
    ON.load(Relaxed) & bit != 0
}

/// Whether the keyboard and the mouse have to be heard.
pub fn hooks() -> bool {
    has(!(ZONES | CORNERS))
}

/// The mod, if it is on.
pub fn cfg(id: &str) -> Option<Mod> {
    CFG.with(|c| c.borrow().iter().find(|m| m.id == id && m.is_enabled).cloned())
}

/// Groups of `keys::HOTKEYS` these need.
pub fn hotkeys(all: &[Mod]) -> u32 {
    let on = |id: &str| all.iter().any(|m| m.id == id && m.is_enabled) as u32;
    on(mods::COLOR) << 4 | on(mods::TIMER) << 5 | on(mods::FOCUS) << 6
}

pub fn start() {
    apply();
    world::on(Topic::Config, apply);
    world::on(Topic::Windows, || {
        let full = crate::tasks::fullscreen().is_some();
        FULL.store(full, Relaxed);
        dim::look();
    });
}

fn apply() {
    let all = mods::load();
    let on = |id: &str| all.iter().any(|m| m.id == id && m.is_enabled);
    let bit = |id: &str, b: u32| if on(id) { b } else { 0 };
    let mut bits = bit(mods::SWITCHER, SWITCH) | bit(mods::CLIPBOARD, CLIP) | bit(mods::ZONES, ZONES) | bit(mods::CORNERS, CORNERS) | bit(mods::OSD, OSD) | bit(mods::DESKMENU, MENU) | bit(mods::ICONS, ICONS) | bit(mods::CAPTURE, SHOT) | bit(mods::MOVER, MOVE) | bit(mods::KEYS, KEYS);
    if all.iter().any(|m| m.id == mods::CAPTURE && m.is_enabled && m.theme().contains("Win")) {
        bits |= SHOT_WIN;
    }
    *ACTS.lock().unwrap() = all.iter().find(|m| m.id == mods::CORNERS).map(|m| mods::CORNER_KEYS.map(|(k, _, first)| m.choice(k).unwrap_or(first).to_owned())).unwrap_or_default();
    CFG.with(|c| *c.borrow_mut() = all);
    if crate::desk::DETACHED.load(Relaxed) {
        return;
    }
    ON.store(bits, Relaxed);
    if bits & CLIP == 0 {
        clip::forget();
    }
    if bits & ICONS == 0 {
        deskmenu::icons_back();
    }
    cursors::apply(cfg(mods::CURSORS).as_ref());
    toasts::apply(cfg(mods::TOASTS).is_some());
    timer::apply();
    dim::look();
}

pub fn stop() {
    ON.store(0, Relaxed);
    CFG.with(|c| c.borrow_mut().clear());
    if !crate::desk::DETACHED.load(Relaxed) {
        cursors::give_back();
        deskmenu::icons_back();
        dim::look();
    }
}

/// After a crash, from the program that watches: the pointers and the icons are Windows' again.
pub fn put_back() {
    cursors::give_back();
    deskmenu::show_icons();
}

fn down(k: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(k.0 as i32) < 0 }
}

// ---------- The keyboard ----------

static HELD: AtomicU32 = AtomicU32::new(0);

/// True when the key is ours and nobody else should get it. Runs inside the hook: nothing slow here.
pub fn key(d: &KBDLLHOOKSTRUCT, press: bool, win: bool) -> bool {
    let vk = VIRTUAL_KEY(d.vkCode as u16);
    // What was ours going down is ours until it goes up.
    if d.vkCode != 0 && HELD.load(Relaxed) == d.vkCode {
        if !press {
            HELD.store(0, Relaxed);
        }
        return true;
    }
    if switcher::key(vk, press, d.flags.contains(LLKHF_ALTDOWN), has(SWITCH) && !FULL.load(Relaxed)) {
        return true;
    }
    if ON.load(Relaxed) == 0 || FULL.load(Relaxed) {
        return false;
    }
    if has(KEYS) && press {
        hud::pressed(vk, win);
    }
    if has(OSD) {
        let step = match vk {
            VK_VOLUME_UP => Some(0.02),
            VK_VOLUME_DOWN => Some(-0.02),
            VK_VOLUME_MUTE => Some(0.0),
            _ => None,
        };
        if vk == VK_VOLUME_MUTE && press {
            HELD.store(d.vkCode, Relaxed);
        }
        if let Some(s) = step {
            if press {
                post(move || hud::volume(s));
            }
            return true;
        }
    }
    if !press || down(VK_CONTROL) || down(VK_MENU) {
        return false;
    }
    let shift = down(VK_SHIFT);
    if has(CLIP) && win && !shift && vk == VK_V {
        HELD.store(d.vkCode, Relaxed);
        post(clip::toggle);
        return true;
    }
    if (has(SHOT) && vk == VK_SNAPSHOT && !win && !shift) || (has(SHOT_WIN) && vk == VK_S && win && shift) {
        HELD.store(d.vkCode, Relaxed);
        post(|| shot::open(false));
        return true;
    }
    false
}

// ---------- The mouse ----------

#[derive(Clone, Copy)]
struct Drag {
    h: isize,
    from: POINT,
    was: RECT,
    /// Which sides follow the pointer: -1 left or top, 1 right or bottom, 0 none. Both 0: the whole window moves.
    sides: (i32, i32),
}

thread_local! {
    // Of the thread of the hooks.
    static DRAG: Cell<Option<Drag>> = const { Cell::new(None) };
    static RIGHT: Cell<bool> = const { Cell::new(false) };
    static LAST: Cell<(u32, POINT)> = const { Cell::new((0, POINT { x: 0, y: 0 })) };
    static CORNER: Cell<(u8, u8)> = const { Cell::new((9, 0)) };
}

/// Where the window goes when the pointer has moved that much.
fn moved(d: &Drag, dx: i32, dy: i32) -> RECT {
    const LEAST: i32 = 160;
    let mut r = d.was;
    match d.sides {
        (0, 0) => (r.left, r.top, r.right, r.bottom) = (r.left + dx, r.top + dy, r.right + dx, r.bottom + dy),
        (x, y) => {
            if x < 0 { r.left = (r.left + dx).min(r.right - LEAST) } else { r.right = (r.right + dx).max(r.left + LEAST) }
            if y < 0 { r.top = (r.top + dy).min(r.bottom - LEAST) } else { r.bottom = (r.bottom + dy).max(r.top + LEAST) }
        }
    }
    r
}

/// Same as `key`, for the mouse.
pub fn mouse(m: u32, d: &MSLLHOOKSTRUCT) -> bool {
    if ON.load(Relaxed) & (MOVE | MENU | ICONS) == 0 {
        return false;
    }
    if let Some(g) = DRAG.get() {
        return match m {
            WM_MOUSEMOVE => {
                let r = moved(&g, d.pt.x - g.from.x, d.pt.y - g.from.y);
                unsafe {
                    let _ = SetWindowPos(HWND(g.h as _), None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS | SWP_NOOWNERZORDER);
                }
                false
            }
            WM_LBUTTONUP | WM_RBUTTONUP => {
                DRAG.set(None);
                // Without it, letting Alt go would open the menu of the program.
                keys::mask();
                true
            }
            _ => false,
        };
    }
    if m == WM_RBUTTONUP && RIGHT.take() {
        let p = d.pt;
        crate::sys::spawn(move || deskmenu::right_click(p));
        return true;
    }
    if FULL.load(Relaxed) || !matches!(m, WM_LBUTTONDOWN | WM_RBUTTONDOWN) {
        return false;
    }
    let at = unsafe { WindowFromPoint(d.pt) };
    if has(MOVE) && down(VK_MENU) && !down(VK_CONTROL) {
        let h = unsafe { GetAncestor(at, GA_ROOT) };
        if !wins::is_app_window(h) || unsafe { IsZoomed(h).as_bool() } {
            return false;
        }
        let mut r = RECT::default();
        unsafe {
            let _ = GetWindowRect(h, &mut r);
        }
        let side = |p: i32, a: i32, b: i32| if p < (a + b) / 2 { -1 } else { 1 };
        let sides = if m == WM_RBUTTONDOWN { (side(d.pt.x, r.left, r.right), side(d.pt.y, r.top, r.bottom)) } else { (0, 0) };
        DRAG.set(Some(Drag { h: h.0 as isize, from: d.pt, was: r, sides }));
        return true;
    }
    if !is_desktop(at) {
        return false;
    }
    if m == WM_RBUTTONDOWN {
        if has(MENU) && !down(VK_SHIFT) {
            RIGHT.set(true);
            return true;
        }
    } else if has(ICONS) {
        let (t, p) = LAST.replace((d.time, d.pt));
        let near = (p.x - d.pt.x).abs() < 5 && (p.y - d.pt.y).abs() < 5;
        if near && d.time.wrapping_sub(t) <= unsafe { GetDoubleClickTime() } {
            LAST.set((0, d.pt));
            let p = d.pt;
            crate::sys::spawn(move || deskmenu::double_click(p));
        }
    }
    false
}

/// The desktop itself, or its icons.
fn is_desktop(h: HWND) -> bool {
    let root = unsafe { GetAncestor(h, GA_ROOT) };
    matches!(wins::class_of(root).as_str(), "Progman" | "WorkerW")
}

// ---------- The corners ----------

static ACTS: std::sync::Mutex<[String; 4]> = std::sync::Mutex::new([const { String::new() }; 4]);

/// The corner of the screen that point is on: 0 and 1 above, 2 and 3 below.
fn corner_of(r: &Rect, x: f32, y: f32) -> Option<u8> {
    let (l, t, right, low) = (x <= r.x + 2.0, y <= r.y + 2.0, x >= r.right() - 3.0, y >= r.bottom() - 3.0);
    match (l, right, t, low) {
        (true, _, true, _) => Some(0),
        (_, true, true, _) => Some(1),
        (true, _, _, true) => Some(2),
        (_, true, _, true) => Some(3),
        _ => None,
    }
}

/// Four times a second, from the thread of the hooks.
pub fn tick() {
    switcher::check();
    if has(CLIP) {
        clip::tick();
    }
    if !has(CORNERS) || FULL.load(Relaxed) {
        return;
    }
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    let (x, y) = (p.x as f32, p.y as f32);
    let now = monitors::all().iter().find(|m| m.rect.contains(x, y)).and_then(|m| corner_of(&m.rect, x, y)).unwrap_or(9);
    let (was, n) = CORNER.get();
    // It has to stay a moment; then, only once until it leaves.
    let n = if now == was { n.saturating_add(1) } else { 0 };
    CORNER.set((now, n));
    if now < 4 && n == 1 && !down(VK_LBUTTON) && !down(VK_RBUTTON) {
        let a = ACTS.lock().unwrap()[now as usize].clone();
        post(move || act(&a));
    }
}

fn act(what: &str) {
    use crate::sys::user;
    match what {
        "desktop" => crate::tasks::press(&[VK_LWIN, VK_D]),
        "tasks" => crate::tasks::press(&[VK_LWIN, VK_TAB]),
        "start" => crate::start::toggle(),
        "control" => crate::bar::act(&crate::bar::Act::Quick, None, crate::bar::place_of("quick"), Skin::glass(0.8, None)),
        "clipboard" => clip::toggle(),
        "capture" => shot::open(false),
        "next" => crate::next_wallpaper(),
        "lock" => user::power(user::Power::Lock),
        "off" => unsafe {
            let _ = PostMessageW(Some(HWND_BROADCAST), WM_SYSCOMMAND, WPARAM(SC_MONITORPOWER as usize), LPARAM(2));
        },
        _ => {}
    }
}

// ---------- Shared ----------

fn cursor() -> (f32, f32) {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    (p.x as f32, p.y as f32)
}

/// Opens a panel on the screen of the pointer: `edge` 4 in the middle, 3 over its bottom, 0 by its left side.
fn on_screen(name: &str, edge: u32, skin: Skin, panel: Box<dyn Panel>, modal: bool) {
    let (x, y) = cursor();
    let Some(m) = crate::skin::monitor_at(x, y) else { return };
    let w = m.work;
    let anchor = match edge {
        0 => rect(w.x, w.cy(), 1.0, 1.0),
        3 => rect(w.cx(), w.bottom(), 1.0, 1.0),
        _ => rect(w.cx(), w.cy(), 1.0, 1.0),
    };
    popup::open(name, Place { anchor, edge, gap: 44.0 }, skin, panel, modal);
}

fn replay_right() {
    let b = |f| INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: f, dwExtraInfo: OWN, ..Default::default() } } };
    unsafe { SendInput(&[b(MOUSEEVENTF_RIGHTDOWN), b(MOUSEEVENTF_RIGHTUP)], size_of::<INPUT>() as i32) };
}

/// The piece of a mod with invented content, for the app and the review pictures. False: it has none.
pub fn sample(ui: &mut Ui, m: &Mod) -> bool {
    let all = ui.c.bounds();
    let skin = Skin::of_panel(m);
    let mut show = |p: &mut dyn Panel, skin: &Skin| {
        let (w, h) = p.size(ui);
        let k = (all.h * 0.94 / h).min(all.w * 0.94 / w).min(p.zoom());
        ui.c.zoom(k, all.cx(), all.cy());
        popup::preview(ui, p, skin, ((all.w - w) / 2.0).round(), ((all.h - h) / 2.0).round());
        ui.c.pop();
    };
    match m.id.as_str() {
        mods::SWITCHER => show(&mut switcher::Switch::sample(m), &skin),
        mods::CLIPBOARD => show(&mut clip::Clips::sample(m), &skin),
        mods::OSD => show(&mut hud::Level::new(m, 0.62, false), &skin),
        mods::KEYS => show(&mut hud::Keys::sample(m), &skin),
        mods::TOASTS => show(&mut toasts::Toasts::sample(m), &toasts::skin_of(m)),
        mods::TIMER => show(&mut timer::Clock::sample(m), &skin),
        mods::DESKMENU => show(&mut popup::Menu::new(deskmenu::entries()), &skin),
        mods::ZONES => zones::draw(ui, all, m.theme(), Some(1)),
        mods::CORNERS => corners_sample(ui, m),
        mods::CAPTURE => shot::sample(ui, false),
        mods::COLOR => shot::sample(ui, true),
        mods::CURSORS => cursors::sample(ui, m),
        mods::FOCUS => dim::sample(ui, m),
        _ => return false,
    }
    true
}

fn corners_sample(ui: &mut Ui, m: &Mod) {
    use velvet_gfx::{Align, Color, Font, VAlign};
    let b = ui.c.bounds().inset(18.0);
    for (i, (k, _, first)) in mods::CORNER_KEYS.into_iter().enumerate() {
        let now = m.choice(k).unwrap_or(first);
        let name = mods::CORNER_ACTIONS.iter().find(|a| a.0 == now).map_or("", |a| a.1);
        let (x, y) = (if i % 2 == 0 { b.x } else { b.right() - 190.0 }, if i < 2 { b.y } else { b.bottom() - 46.0 });
        let r = rect(x, y, 190.0, 46.0);
        let ink = Skin::glass(0.8, None).panel(&mut ui.c, r, 15.0);
        ui.c.text(name, r, &Font::ui(14.0).weight(560), ink.fade(if now == "none" { 0.5 } else { 1.0 }), Align::Center, VAlign::Middle);
        let (cx, cy) = (if i % 2 == 0 { 0.0 } else { ui.c.w }, if i < 2 { 0.0 } else { ui.c.h });
        ui.c.circle(cx, cy, 15.0, if now == "none" { Color::WHITE.a(0.35) } else { crate::skin::accent() });
    }
}

/// Closes a panel by name in a moment, and only the last one asked counts.
fn close_later(name: &'static str, ms: u64) {
    thread_local!(static T: RefCell<std::collections::HashMap<&'static str, u64>> = Default::default());
    let t = window::timer(ms, false, move || popup::close(name));
    if let Some(old) = T.with(|m| m.borrow_mut().insert(name, t)) {
        window::stop_timer(old);
    }
}

#[test]
fn corners_are_only_the_corners() {
    let r = rect(0.0, 0.0, 1920.0, 1080.0);
    assert_eq!([(0.0, 0.0), (1919.0, 0.0), (0.0, 1079.0), (1919.0, 1079.0)].map(|(x, y)| corner_of(&r, x, y)), [Some(0), Some(1), Some(2), Some(3)]);
    assert!([(960.0, 0.0), (0.0, 540.0), (30.0, 30.0)].iter().all(|(x, y)| corner_of(&r, *x, *y).is_none()));
}

#[test]
fn a_window_follows_the_pointer_and_never_turns_inside_out() {
    let was = RECT { left: 100, top: 100, right: 500, bottom: 400 };
    let d = |sides| Drag { h: 0, from: POINT::default(), was, sides };
    assert_eq!(moved(&d((0, 0)), 10, -20), RECT { left: 110, top: 80, right: 510, bottom: 380 });
    assert_eq!(moved(&d((1, 1)), 50, 60), RECT { left: 100, top: 100, right: 550, bottom: 460 });
    let r = moved(&d((-1, -1)), 900, 900);
    assert!(r.right - r.left == 160 && r.bottom - r.top == 160 && r.right == 500);
}
