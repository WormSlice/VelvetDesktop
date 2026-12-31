//! See-through Explorer: each of its windows lets a little light in, over a pane of blurred glass of ours right behind it.
//! Nothing runs inside Explorer. Text also lets some light in, as it is the same window.
use crate::{wins, world};
use std::cell::RefCell;
use std::collections::HashMap;
use velvet_core::mods;
use velvet_gfx::Color;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{s, w};

struct Glass {
    pane: HWND,
    /// What Explorer had before: extended style and opacity.
    was: (i32, Option<u8>),
}

#[derive(Default)]
struct State {
    hooks: Vec<HWINEVENTHOOK>,
    windows: HashMap<isize, Glass>,
    tint: Color,
    alpha: u8,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

pub fn start() {
    apply();
    world::on(world::Topic::Config, apply);
}

fn apply() {
    if crate::desk::DETACHED.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    let Some(m) = mods::load().into_iter().find(|m| m.id == mods::EXPLORER && m.is_enabled) else { return stop() };
    let (c, a) = match m.theme() {
        "Negro" => (0x08080A, 0.59),
        "Azul noche" => (0x0A1430, 0.55),
        "Morado" => (0x240E34, 0.55),
        "Vino" => (0x300A14, 0.55),
        _ => (0x202226, 0.53),
    };
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.tint = Color::parse(&m.bar_color).unwrap_or(Color::hex(c)).a(a);
        // 25, 50 and 75 were the three levels of before.
        s.alpha = (254.0 - m.glass_blur as f32 * 0.88) as u8;
        if s.hooks.is_empty() {
            for (from, to) in [
                (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
                (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
                (EVENT_OBJECT_CREATE, EVENT_OBJECT_REORDER),
                (EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE),
                (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
            ] {
                s.hooks.push(unsafe { SetWinEventHook(from, to, None, Some(event), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS) });
            }
        }
        for (h, g) in &s.windows {
            style(HWND(*h as _), g.pane, s.tint, s.alpha);
        }
    });
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(0));
    }
}

pub fn stop() {
    let s = STATE.with(|s| s.take());
    for h in s.hooks {
        unsafe {
            let _ = UnhookWinEvent(h);
        }
    }
    for (h, g) in s.windows {
        release(HWND(h as _), g);
    }
}

unsafe extern "system" fn each(h: HWND, _: LPARAM) -> windows_core::BOOL {
    if is_explorer(h) && unsafe { IsWindowVisible(h).as_bool() } {
        track(h);
    }
    true.into()
}

fn is_explorer(h: HWND) -> bool {
    wins::class_of(h) == "CabinetWClass"
}

unsafe extern "system" fn event(_: HWINEVENTHOOK, ev: u32, h: HWND, object: i32, _: i32, _: u32, _: u32) {
    if object != 0 {
        return;
    }
    let key = h.0 as isize;
    let known = STATE.with(|s| s.try_borrow().is_ok_and(|s| s.windows.contains_key(&key)));
    if known {
        if ev == EVENT_OBJECT_DESTROY || unsafe { !IsWindow(Some(h)).as_bool() } {
            if let Some(g) = STATE.with(|s| s.borrow_mut().windows.remove(&key)) {
                release(h, g);
            }
        } else {
            follow(h);
        }
    } else if (ev == EVENT_OBJECT_SHOW || ev == EVENT_OBJECT_CREATE) && is_explorer(h) {
        track(h);
    }
    if ev == EVENT_SYSTEM_FOREGROUND || ev == EVENT_OBJECT_REORDER {
        let all: Vec<isize> = STATE.with(|s| s.try_borrow().map(|s| s.windows.keys().copied().collect()).unwrap_or_default());
        for h in all {
            follow(HWND(h as _));
        }
    }
}

fn track(h: HWND) {
    let key = h.0 as isize;
    if STATE.with(|s| s.borrow().windows.contains_key(&key)) {
        return;
    }
    unsafe {
        let old = GetWindowLongW(h, GWL_EXSTYLE);
        let (mut a, mut f) = (255u8, LAYERED_WINDOW_ATTRIBUTES_FLAGS(0));
        let had = old as u32 & WS_EX_LAYERED.0 != 0 && GetLayeredWindowAttributes(h, None, Some(&mut a), Some(&mut f)).is_ok() && f.0 & LWA_ALPHA.0 != 0;
        let Some(pane) = pane() else { return };
        let (tint, alpha) = STATE.with(|s| {
            let mut s = s.borrow_mut();
            s.windows.insert(key, Glass { pane, was: (old, had.then_some(a)) });
            (s.tint, s.alpha)
        });
        style(h, pane, tint, alpha);
    }
    follow(h);
}

fn pane() -> Option<HWND> {
    static CLASS: std::sync::Once = std::sync::Once::new();
    unsafe extern "system" fn plain(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        unsafe { DefWindowProcW(h, m, w, l) }
    }
    unsafe {
        let me = GetModuleHandleW(None).ok()?;
        CLASS.call_once(|| {
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(plain), hInstance: me.into(), lpszClassName: w!("VelvetPane"), ..Default::default() });
        });
        let h = CreateWindowExW(WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT, w!("VelvetPane"), w!(""), WS_POPUP | WS_THICKFRAME, -32000, -32000, 10, 10, None, None, Some(me.into()), None).ok()?;
        let _ = DwmExtendFrameIntoClientArea(h, &MARGINS { cxLeftWidth: -1, cxRightWidth: -1, cyTopHeight: -1, cyBottomHeight: -1 });
        // No outline of its own, and the round corners of Explorer.
        for (what, v) in [(DWMWA_BORDER_COLOR, 0xFFFF_FFFEu32), (DWMWA_WINDOW_CORNER_PREFERENCE, 2)] {
            let _ = DwmSetWindowAttribute(h, what, &v as *const _ as _, 4);
        }
        Some(h)
    }
}

#[repr(C)]
struct Accent {
    state: i32,
    flags: i32,
    color: u32,
    animation: i32,
}
#[repr(C)]
struct Attribute {
    what: i32,
    data: *mut Accent,
    size: usize,
}

fn style(target: HWND, pane: HWND, c: Color, alpha: u8) {
    unsafe {
        type Set = unsafe extern "system" fn(HWND, *mut Attribute) -> i32;
        // Not in the headers, though every version since Windows 10 has it. Applied to our own window only.
        if let Some(f) = GetModuleHandleW(w!("user32.dll")).ok().and_then(|m| GetProcAddress(m, s!("SetWindowCompositionAttribute"))) {
            let f: Set = std::mem::transmute(f);
            let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u32;
            let mut a = Accent { state: 4, flags: 2, color: b(c.a) << 24 | b(c.b) << 16 | b(c.g) << 8 | b(c.r), animation: 0 };
            f(pane, &mut Attribute { what: 19, data: &mut a, size: size_of::<Accent>() });
        }
        SetWindowLongW(target, GWL_EXSTYLE, GetWindowLongW(target, GWL_EXSTYLE) | WS_EX_LAYERED.0 as i32);
        let _ = SetLayeredWindowAttributes(target, COLORREF(0), alpha, LWA_ALPHA);
    }
}

/// Puts the pane right behind its window.
fn follow(h: HWND) {
    let Some(pane) = STATE.with(|s| s.try_borrow().ok().and_then(|s| s.windows.get(&(h.0 as isize)).map(|g| g.pane))) else { return };
    unsafe {
        if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() || wins::is_cloaked(h) {
            let _ = ShowWindow(pane, SW_HIDE);
            return;
        }
        let r = wins::frame(h);
        let _ = SetWindowPos(pane, Some(h), r.x as i32, r.y as i32, r.w as i32, r.h as i32, SWP_NOACTIVATE | SWP_SHOWWINDOW);
    }
}

fn release(h: HWND, g: Glass) {
    unsafe {
        if IsWindow(Some(h)).as_bool() {
            match g.was.1 {
                Some(a) => {
                    let _ = SetLayeredWindowAttributes(h, COLORREF(0), a, LWA_ALPHA);
                }
                None => {
                    SetWindowLongW(h, GWL_EXSTYLE, g.was.0);
                }
            }
        }
        let _ = DestroyWindow(g.pane);
    }
}
