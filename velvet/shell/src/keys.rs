//! The Windows key for our menu, Win+A for the control centre, holding Win for the guide, and shortcuts of the mods.
use crate::tasks::OWN;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::time::Instant;
use velvet_gfx::window::post;
use windows::Win32::Foundation::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub static START: AtomicBool = AtomicBool::new(false);
pub static CONTROL: AtomicBool = AtomicBool::new(false);
pub static GUIDE: AtomicBool = AtomicBool::new(false);
/// Our bar is on: there are no Windows buttons to watch.
pub static OWN_BAR: AtomicBool = AtomicBool::new(false);

static WIN: AtomicBool = AtomicBool::new(false);
static OTHER: AtomicBool = AtomicBool::new(false);
static SWALLOW: AtomicBool = AtomicBool::new(false);
static WIN_AT: AtomicU64 = AtomicU64::new(0);
static THREAD: AtomicU32 = AtomicU32::new(0);

fn now() -> u64 {
    static T: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    T.get_or_init(Instant::now).elapsed().as_millis() as u64
}

/// An unused key: with it, Windows does not see "Win alone" and keeps its own menu closed.
pub fn mask() {
    unsafe {
        keybd_event(0xFF, 0, KEYBD_EVENT_FLAGS(0), OWN);
        keybd_event(0xFF, 0, KEYEVENTF_KEYUP, OWN);
    }
}

// Hooks must answer at once: they only note things and hand the work over with `post`.
unsafe extern "system" fn keyboard(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        let d = &*(l.0 as *const KBDLLHOOKSTRUCT);
        if code >= 0 && d.dwExtraInfo != OWN {
            let down = matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
            let win = d.vkCode == VK_LWIN.0 as u32 || d.vkCode == VK_RWIN.0 as u32;
            if !win && crate::extra::key(d, down, WIN.load(Relaxed)) {
                if WIN.load(Relaxed) {
                    if !OTHER.swap(true, Relaxed) && GUIDE.load(Relaxed) {
                        post(|| crate::small::guide(false));
                    }
                    mask();
                }
                return LRESULT(1);
            }
            if win && down {
                if !WIN.swap(true, Relaxed) {
                    OTHER.store(false, Relaxed);
                    WIN_AT.store(now(), Relaxed);
                    if START.load(Relaxed) {
                        // Windows decides as the key goes up, before a mask sent then: send it now too.
                        mask();
                    }
                }
            } else if win {
                let alone = WIN.swap(false, Relaxed) && !OTHER.load(Relaxed);
                let held = now() - WIN_AT.load(Relaxed) > HOLD;
                if GUIDE.load(Relaxed) && held {
                    post(|| crate::small::guide(false));
                    if alone {
                        mask();
                    }
                } else if alone && START.load(Relaxed) {
                    post(crate::start::toggle);
                    // Hold this release back and send it again behind another mask.
                    mask();
                    keybd_event(d.vkCode as u8, d.scanCode as u8, KEYEVENTF_KEYUP | KEYBD_EVENT_FLAGS(d.flags.0 & 1), OWN);
                    return LRESULT(1);
                }
            } else if down && WIN.load(Relaxed) {
                if !OTHER.swap(true, Relaxed) && GUIDE.load(Relaxed) {
                    post(|| crate::small::guide(false));
                }
                if d.vkCode == VK_A.0 as u32 && CONTROL.load(Relaxed) && GetAsyncKeyState(VK_CONTROL.0 as i32) >= 0 && GetAsyncKeyState(VK_SHIFT.0 as i32) >= 0 {
                    mask();
                    post(|| crate::control::toggle(crate::bar::place_of("quick")));
                    return LRESULT(1);
                }
            }
        }
        CallNextHookEx(None, code, w, l)
    }
}

/// Clicks on the buttons of Windows' own bar, when ours is off.
unsafe extern "system" fn mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        let m = w.0 as u32;
        let d = &*(l.0 as *const MSLLHOOKSTRUCT);
        if code >= 0 && d.dwExtraInfo != OWN && crate::extra::mouse(m, d) {
            return LRESULT(1);
        }
        if code >= 0 && m != WM_MOUSEMOVE {
            if matches!(m, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN) && WIN.load(Relaxed) {
                OTHER.store(true, Relaxed);
            }
            if m == WM_LBUTTONDOWN && !WIN.load(Relaxed) && !OWN_BAR.load(Relaxed) && let Some((s, q)) = crate::taskbar::buttons() {
                let (x, y) = (d.pt.x as f32, d.pt.y as f32);
                let hit = if START.load(Relaxed) && s.contains(x, y) {
                    post(crate::start::toggle);
                    true
                } else if CONTROL.load(Relaxed) && q.contains(x, y) {
                    post(|| crate::control::toggle(crate::bar::place_of("quick")));
                    true
                } else {
                    false
                };
                if hit {
                    SWALLOW.store(true, Relaxed);
                    return LRESULT(1);
                }
            }
            if m == WM_LBUTTONUP && SWALLOW.swap(false, Relaxed) {
                return LRESULT(1);
            }
        }
        CallNextHookEx(None, code, w, l)
    }
}

const HOLD: u64 = 850;

/// Shortcuts of the mods: id, keys. Asked for only while their mod is on.
const HOTKEYS: &[(i32, HOT_KEY_MODIFIERS, VIRTUAL_KEY)] = &[
    (1, HOT_KEY_MODIFIERS(MOD_WIN.0 | MOD_CONTROL.0), VK_T),
    (11, HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_SHIFT.0), VK_1),
    (12, HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_SHIFT.0), VK_2),
    (13, HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_SHIFT.0), VK_3),
    (21, HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_SHIFT.0), VK_F1),
    (22, HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_SHIFT.0), VK_F2),
    (23, HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_SHIFT.0), VK_F3),
    (31, MOD_ALT, VK_SPACE),
    (41, HOT_KEY_MODIFIERS(MOD_WIN.0 | MOD_ALT.0), VK_C),
    (42, HOT_KEY_MODIFIERS(MOD_WIN.0 | MOD_ALT.0), VK_P),
    (43, HOT_KEY_MODIFIERS(MOD_WIN.0 | MOD_ALT.0), VK_O),
];

/// Bits of the groups of `HOTKEYS` in use: 1 on top, 2 animations with numbers, 4 quick search, 8 animations with F1 to F3,
/// 16 colour, 32 timer, 64 concentration.
pub static WANTED: AtomicU32 = AtomicU32::new(0);
const RELOAD: u32 = WM_APP + 2;

pub fn wanted_changed() {
    let t = THREAD.load(Relaxed);
    if t != 0 {
        unsafe {
            let _ = PostThreadMessageW(t, RELOAD, WPARAM(0), LPARAM(0));
        }
    }
}

pub fn start() {
    if crate::desk::DETACHED.load(Relaxed) {
        return;
    }
    std::thread::spawn(|| unsafe {
        use windows::Win32::System::Threading::*;
        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
        THREAD.store(GetCurrentThreadId(), Relaxed);
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
        let mut hooks: Vec<HHOOK> = vec![];
        let mut on = vec![];
        SetTimer(None, 0, 250, None);
        let mut m = MSG::default();
        let mut ticks = 0u32;
        crate::extra::zones::listen();
        let mut shown = false;
        let _ = PostThreadMessageW(GetCurrentThreadId(), RELOAD, WPARAM(0), LPARAM(0));
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            match m.message {
                RELOAD => {
                    let want = WANTED.load(Relaxed);
                    for (id, mods, vk) in HOTKEYS {
                        let group = match id {
                            1 => 1,
                            31 => 4,
                            41..=43 => 16 << (id - 41),
                            21.. => 8,
                            _ => 2,
                        };
                        let has = on.contains(id);
                        if want & group != 0 && !has {
                            if RegisterHotKey(None, *id, *mods | MOD_NOREPEAT, vk.0 as u32).is_ok() {
                                on.push(*id);
                            } else {
                                crate::log(&format!("atajo {id} ocupado por otro programa"));
                            }
                        } else if want & group == 0 && has {
                            let _ = UnregisterHotKey(None, *id);
                            on.retain(|x| x != id);
                        }
                    }
                    ticks = 0;
                }
                WM_HOTKEY => {
                    let id = m.wParam.0 as i32;
                    post(move || crate::small::hotkey(id));
                }
                WM_TIMER => {
                    let (s, c, g) = (START.load(Relaxed), CONTROL.load(Relaxed), GUIDE.load(Relaxed));
                    let any = s || c || g || crate::extra::hooks();
                    crate::extra::tick();
                    // Windows drops hooks silently when the PC is busy: put them again now and then.
                    if ticks % 240 == 0 || (hooks.is_empty() == any) {
                        hooks.drain(..).for_each(|h| {
                            let _ = UnhookWindowsHookEx(h);
                        });
                        if any {
                            hooks.extend(SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard), None, 0));
                            hooks.extend(SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), None, 0));
                        }
                    }
                    ticks += 1;
                    let holding = g && WIN.load(Relaxed) && !OTHER.load(Relaxed) && now() - WIN_AT.load(Relaxed) > HOLD;
                    if holding && !shown {
                        mask();
                        post(|| crate::small::guide(true));
                    }
                    shown = holding;
                    if (s || c) && !OWN_BAR.load(Relaxed) && ticks % 12 == 1 {
                        std::thread::spawn(|| {
                            let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
                            crate::taskbar::look();
                        });
                    }
                }
                _ => {
                    DispatchMessageW(&m);
                }
            }
        }
    });
}
