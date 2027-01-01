//! Concentration: a dark sheet right behind the window in use, on every screen.
use super::*;
use crate::tasks;
use std::rc::Rc;
use velvet_gfx::window::{Kind, View, Window};
use velvet_gfx::Color;

thread_local! {
    static SHEETS: RefCell<Vec<(Rc<Window>, (Rect, f32))>> = const { RefCell::new(vec![]) };
    static TIMER: Cell<Option<u64>> = const { Cell::new(None) };
    static PAUSED: Cell<bool> = const { Cell::new(false) };
    static FRONT: Cell<isize> = const { Cell::new(0) };
}

struct Sheet(f32);

impl View for Sheet {
    fn paint(&mut self, ui: &mut Ui, _: &Window) {
        ui.c.fill(ui.c.bounds(), 0.0, Color::BLACK.a(self.0));
    }
}

fn strength(m: &Mod) -> f32 {
    0.15 + 0.7 * m.glass_blur as f32 / 100.0
}

fn clear() {
    FRONT.set(0);
    SHEETS.with(|s| s.borrow_mut().drain(..).for_each(|(w, _)| w.leave((0.0, 0.0), 1.0, 0.2)));
}

pub fn toggle() {
    PAUSED.set(!PAUSED.get());
    clear();
    look();
    crate::small::note("\u{E7B3}", if PAUSED.get() { "Concentración en pausa" } else { "Concentración encendida" });
}

/// Starts or stops it, as the mod says.
pub fn look() {
    let on = !crate::desk::DETACHED.load(Relaxed) && !PAUSED.get() && cfg(mods::FOCUS).is_some();
    if on && TIMER.get().is_none() {
        TIMER.set(Some(window::timer(200, true, follow)));
    } else if !on && let Some(t) = TIMER.take() {
        window::stop_timer(t);
        clear();
    }
}

fn follow() {
    let Some(m) = cfg(mods::FOCUS) else { return };
    let f = unsafe { GetForegroundWindow() };
    // One of our panels is open for a moment.
    if f.is_invalid() || wins::pid_of(f) == std::process::id() {
        return;
    }
    if !wins::is_app_window(f) || tasks::fullscreen().is_some() {
        if FRONT.get() != 0 {
            clear();
        }
        return;
    }
    let screens: Vec<(Rect, f32)> = monitors::all().iter().map(|s| (s.rect, strength(&m))).collect();
    if SHEETS.with(|s| s.borrow().iter().map(|s| s.1).ne(screens.iter().copied())) {
        clear();
        for r in screens {
            let kind = Kind::Overlay { topmost: false, activate: false, click_through: true };
            if let Ok(w) = Window::new(&crate::gpu(), "Concentración de Velvet", kind, r.0, Box::new(Sheet(r.1))) {
                w.show(false);
                w.enter((0.0, 0.0), 1.0, 0.3);
                SHEETS.with(|s| s.borrow_mut().push((w, r)));
            }
        }
    }
    let first = SHEETS.with(|s| s.borrow().first().map(|s| s.0.hwnd));
    let top = unsafe { GetWindowLongW(f, GWL_EXSTYLE) } as u32 & WS_EX_TOPMOST.0 != 0;
    let right = FRONT.get() == f.0 as isize && (top || unsafe { GetWindow(f, GW_HWNDNEXT) }.ok() == first);
    if !right {
        FRONT.set(f.0 as isize);
        let mut after = if top { HWND_TOP } else { f };
        for w in SHEETS.with(|s| s.borrow().iter().map(|s| s.0.hwnd).collect::<Vec<_>>()) {
            unsafe {
                let _ = SetWindowPos(w, Some(after), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
            after = w;
        }
    }
}

pub fn sample(ui: &mut Ui, m: &Mod) {
    let b = ui.c.bounds();
    let page = |ui: &mut Ui, r: Rect, c: u32| {
        ui.c.shadow(r, 10.0, 18.0, 6.0, Color::BLACK.a(0.4));
        ui.c.fill(r, 10.0, Color::hex(c));
        ui.c.fill(rect(r.x + 12.0, r.y + 10.0, 46.0, 7.0), 3.5, Color::BLACK.a(0.25));
        for i in 0..5 {
            ui.c.fill(rect(r.x + 18.0, r.y + 38.0 + i as f32 * 18.0, r.w * [0.7, 0.55, 0.78, 0.4, 0.62][i], 7.0), 3.5, Color::BLACK.a(0.16));
        }
    };
    page(ui, rect(b.w * 0.08, b.h * 0.1, b.w * 0.42, b.h * 0.66), 0xDCE6EE);
    page(ui, rect(b.w * 0.56, b.h * 0.2, b.w * 0.36, b.h * 0.7), 0xEADFC9);
    ui.c.fill(b, 0.0, Color::BLACK.a(strength(m)));
    page(ui, rect(b.w * 0.3, b.h * 0.17, b.w * 0.42, b.h * 0.68), 0xFBFBFA);
}
