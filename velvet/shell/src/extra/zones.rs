//! Shift while dragging a window shows the zones; it takes the one it is dropped on.
use super::*;
use std::rc::Rc;
use std::sync::atomic::AtomicIsize;
use velvet_gfx::window::{Kind, View, Window};
use velvet_gfx::Color;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};

static MOVING: AtomicIsize = AtomicIsize::new(0);

struct Live {
    win: Rc<Window>,
    work: Rect,
}

thread_local! {
    static LIVE: RefCell<Option<Live>> = const { RefCell::new(None) };
    static AT: Cell<Option<usize>> = const { Cell::new(None) };
}

/// Each design as pieces of the free screen, 0 to 1.
fn layout(theme: &str) -> Vec<Rect> {
    let third = 1.0 / 3.0;
    match theme {
        "Tres columnas" => (0..3).map(|i| rect(i as f32 * third, 0.0, third, 1.0)).collect(),
        "Centro ancho" => vec![rect(0.0, 0.0, 0.25, 1.0), rect(0.25, 0.0, 0.5, 1.0), rect(0.75, 0.0, 0.25, 1.0)],
        "Uno y dos" => vec![rect(0.0, 0.0, 0.6, 1.0), rect(0.6, 0.0, 0.4, 0.5), rect(0.6, 0.5, 0.4, 0.5)],
        "Cuatro" => (0..4).map(|i| rect((i % 2) as f32 * 0.5, (i / 2) as f32 * 0.5, 0.5, 0.5)).collect(),
        _ => vec![rect(0.0, 0.0, 0.5, 1.0), rect(0.5, 0.0, 0.5, 1.0)],
    }
}

fn places(theme: &str, all: Rect, gap: f32) -> Vec<Rect> {
    let f = all.inset(gap / 2.0);
    layout(theme).into_iter().map(|z| rect(f.x + z.x * f.w, f.y + z.y * f.h, z.w * f.w, z.h * f.h).inset(gap / 2.0)).collect()
}

/// From the thread of the hooks.
pub fn listen() {
    unsafe extern "system" fn heard(_: HWINEVENTHOOK, e: u32, h: HWND, object: i32, _: i32, _: u32, _: u32) {
        if object != OBJID_WINDOW.0 || !has(ZONES) {
            return;
        }
        if e == EVENT_SYSTEM_MOVESIZEEND {
            if MOVING.swap(0, Relaxed) != 0 {
                let h = h.0 as isize;
                post(move || finish(h));
            }
            return;
        }
        // By the edges it is being resized, not moved.
        let (x, y) = cursor();
        if wins::is_app_window(h) && (unsafe { IsZoomed(h).as_bool() } || wins::frame(h).inset(6.0).contains(x, y)) {
            MOVING.store(h.0 as isize, Relaxed);
            post(follow);
        }
    }
    unsafe {
        let _ = SetWinEventHook(EVENT_SYSTEM_MOVESIZESTART, EVENT_SYSTEM_MOVESIZEEND, None, Some(heard), 0, 0, WINEVENT_OUTOFCONTEXT);
    }
}

fn close() {
    AT.set(None);
    if let Some(l) = LIVE.with(|l| l.borrow_mut().take()) {
        l.win.leave((0.0, 0.0), 1.0, 0.12);
    }
}

/// Thirty times a second, only while a window is being moved.
fn follow() {
    if MOVING.load(Relaxed) == 0 {
        return;
    }
    let (x, y) = cursor();
    match cfg(mods::ZONES).filter(|_| down(VK_SHIFT)).zip(crate::skin::monitor_at(x, y)) {
        None => close(),
        Some((m, mon)) => {
            if LIVE.with(|l| l.borrow().as_ref().is_none_or(|l| l.work != mon.work)) {
                close();
                let kind = Kind::Overlay { topmost: true, activate: false, click_through: true };
                if let Ok(win) = Window::new(&crate::gpu(), "Zonas de Velvet", kind, mon.work, Box::new(Zones(m.theme().into()))) {
                    win.show(false);
                    win.enter((0.0, 0.0), 1.0, 0.14);
                    LIVE.with(|l| *l.borrow_mut() = Some(Live { win, work: mon.work }));
                }
            }
            let at = places(m.theme(), mon.work, 10.0 * mon.scale).iter().position(|z| z.inset(-6.0 * mon.scale).contains(x, y));
            if AT.replace(at) != at {
                LIVE.with(|l| l.borrow().iter().for_each(|l| l.win.redraw()));
            }
        }
    }
    window::timer(33, false, follow);
}

fn finish(h: isize) {
    let (at, work) = (AT.get(), LIVE.with(|l| l.borrow().as_ref().map(|l| l.work)));
    close();
    let (Some(at), Some(work), Some(m)) = (at, work, cfg(mods::ZONES)) else { return };
    let Some(mon) = crate::skin::monitor_at(work.cx(), work.cy()) else { return };
    let Some(z) = places(m.theme(), work, 10.0 * mon.scale).get(at).copied() else { return };
    let h = HWND(h as _);
    unsafe {
        if IsZoomed(h).as_bool() {
            let _ = ShowWindow(h, SW_RESTORE);
        }
        // What Windows calls the window has a border that is not seen.
        let (f, mut o) = (wins::frame(h), RECT::default());
        let _ = GetWindowRect(h, &mut o);
        let (l, t, r, b) = (f.x - o.left as f32, f.y - o.top as f32, o.right as f32 - f.right(), o.bottom as f32 - f.bottom());
        let _ = SetWindowPos(h, None, (z.x - l) as i32, (z.y - t) as i32, (z.w + l + r) as i32, (z.h + t + b) as i32, SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS);
    }
}

struct Zones(String);

impl View for Zones {
    fn paint(&mut self, ui: &mut Ui, _: &Window) {
        draw(ui, ui.c.bounds(), &self.0, AT.get());
    }
}

pub fn draw(ui: &mut Ui, all: Rect, theme: &str, at: Option<usize>) {
    for (i, z) in places(theme, all, 10.0).into_iter().enumerate() {
        let t = ui.on(velvet_gfx::ui::id(("zone", i)), at == Some(i));
        ui.c.fill(z, 14.0, Color::BLACK.a(0.34).mix(crate::skin::accent().a(0.5), t));
        ui.c.stroke(z.inset(1.0), 13.0, 2.0, Color::WHITE.a(0.4 + 0.5 * t));
    }
}

#[test]
fn every_design_covers_the_screen_once() {
    for t in mods::info_of(mods::ZONES).unwrap().themes {
        let l = layout(t);
        assert!((l.iter().map(|z| z.w * z.h).sum::<f32>() - 1.0).abs() < 1e-4, "{t}");
        let p = places(t, rect(0.0, 0.0, 1920.0, 1032.0), 10.0);
        assert!(p.iter().enumerate().all(|(i, a)| p[i + 1..].iter().all(|b| !a.intersects(b))), "{t}");
    }
}
