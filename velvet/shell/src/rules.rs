//! When the wallpapers rest: another window covers them, battery, remote desktop, locked session, the user's own rules.
use crate::monitors::{self, Monitor};
use crate::walls;
use crate::wins;
use std::cell::Cell;
use velvet_core::settings::{AppRule, Performance, Settings, rule};
use velvet_gfx::{Rect, window};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Shell::{QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetSystemMetrics, SM_REMOTESESSION};

thread_local! {
    static USER: Cell<bool> = const { Cell::new(false) };
    static LOCKED: Cell<bool> = const { Cell::new(false) };
    static SAVER: Cell<bool> = const { Cell::new(false) };
    static RULES: std::cell::RefCell<(Vec<AppRule>, bool)> = Default::default();
}

pub fn start() {
    reload();
    let every = Settings::load().process_interval.clamp(200, 5000) as u64;
    window::timer(every, true, check);
}

pub fn reload() {
    RULES.with(|r| *r.borrow_mut() = (velvet_core::load("AppRules.json"), Performance::load().optimized));
}

/// The user stops or resumes the wallpaper by hand. Returns whether it is now stopped.
pub fn toggle() -> bool {
    let p = !USER.with(|u| u.get());
    USER.with(|u| u.set(p));
    check();
    p
}

pub fn is_paused() -> bool {
    USER.with(|u| u.get())
}

pub fn set_locked(on: bool) {
    LOCKED.with(|l| l.set(on));
    check();
}

pub fn is_locked() -> bool {
    LOCKED.with(|l| l.get())
}

/// The screensaver shows the wallpaper itself: it must keep moving.
pub fn set_screensaver(on: bool) {
    SAVER.with(|l| l.set(on));
    check();
}

/// The person asked Velvet to use as little as possible.
pub fn optimized() -> bool {
    RULES.with(|r| r.borrow().1)
}

fn covers(w: &Rect, area: &Rect) -> bool {
    w.x <= area.x + 1.0 && w.y <= area.y + 1.0 && w.right() >= area.right() - 1.0 && w.bottom() >= area.bottom() - 1.0
}

/// Share of the area that no window hides, looked at on a grid.
fn free_share(windows: &[Rect], area: &Rect) -> f32 {
    const N: usize = 24;
    let mut free = 0;
    for y in 0..N {
        for x in 0..N {
            let (px, py) = (area.x + (x as f32 + 0.5) / N as f32 * area.w, area.y + (y as f32 + 0.5) / N as f32 * area.h);
            free += !windows.iter().any(|w| w.contains(px, py)) as usize;
        }
    }
    free as f32 / (N * N) as f32
}

pub fn check() {
    let Some(walls) = walls::get() else { return };
    let s = walls.settings.borrow().clone();
    let volume = s.volume as f32 / 100.0;
    if SAVER.with(|l| l.get()) {
        return walls.control(|_| (false, s.screensaver_volume as f32 / 100.0));
    }
    let remote = s.remote_pause == rule::PAUSE && unsafe { GetSystemMetrics(SM_REMOTESESSION) } != 0;
    let stop = is_paused()
        || optimized()
        || LOCKED.with(|l| l.get())
        || remote
        || (s.battery_pause == rule::PAUSE && crate::sys::pc::on_battery())
        || (s.saver_pause == rule::PAUSE && crate::sys::pc::saver_on());
    if stop {
        return walls.control(|_| (true, 0.0));
    }
    // 2 = only while a game has the screen for itself.
    if s.pause_algorithm == 2 {
        let game = unsafe { SHQueryUserNotificationState() } == Ok(QUNS_RUNNING_D3D_FULL_SCREEN);
        return walls.control(|_| (game, volume));
    }
    let front = unsafe { GetForegroundWindow() };
    let list: Vec<HWND> = if s.pause_algorithm == 0 { wins::is_app_window(front).then_some(front).into_iter().collect() } else { wins::visible() };
    let names = RULES.with(|r| r.borrow().0.clone());
    if !names.is_empty() {
        let named = |h: &HWND| wins::exe_of(*h).and_then(|p| p.file_stem().map(|n| n.to_string_lossy().to_lowercase()));
        if list.iter().filter_map(named).any(|n| names.iter().any(|r| r.rule == rule::PAUSE && r.app_name.to_lowercase() == n)) {
            return walls.control(|_| (true, 0.0));
        }
    }
    let placed: Vec<(isize, Rect)> = list.iter().map(|h| (monitors::of_window(*h), wins::frame(*h))).collect();
    let on = |m: &Monitor| -> Vec<Rect> { placed.iter().filter(|p| p.0 == m.handle).map(|p| p.1).collect() };
    let rest = |m: &Monitor| {
        let w = on(m);
        let covered = match s.pause_algorithm {
            3 => free_share(&w, &m.work) <= s.grid_threshold as f32,
            _ => w.iter().any(|w| covers(w, &m.work)),
        };
        s.fullscreen_pause == rule::PAUSE && (covered || (s.focus_pause == rule::PAUSE && !w.is_empty()))
    };
    let any = walls.walls.borrow().iter().any(|w| rest(&w.mon));
    let desktop = placed.is_empty();
    walls.control(|m| {
        let pause = if s.pause_scope == 1 { any } else { rest(m) };
        let speaks = s.audio_displays == 1 || m.primary;
        (pause, if !speaks || (s.audio_only_desktop && !desktop) { 0.0 } else { volume })
    });
}

#[test]
fn half_covered_is_half_free() {
    let a = velvet_gfx::rect(0.0, 0.0, 100.0, 100.0);
    assert!((free_share(&[velvet_gfx::rect(0.0, 0.0, 50.0, 100.0)], &a) - 0.5).abs() < 0.01);
    assert!(covers(&velvet_gfx::rect(-8.0, -8.0, 116.0, 116.0), &a));
}
