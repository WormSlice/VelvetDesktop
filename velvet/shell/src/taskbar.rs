//! Windows' own bar: hidden while ours is on, and always given back, also after a crash.
use serde::{Deserialize, Serialize};
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use velvet_gfx::{Rect, window};
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::w;

const FILE: &str = "dock_restore.json";

#[derive(Default, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
struct Before {
    was_auto_hide: bool,
}

/// On the way out: nothing hides it again.
static LEAVING: AtomicBool = AtomicBool::new(false);

thread_local! {
    static GUARD: Cell<Option<u64>> = const { Cell::new(None) };
    /// As it was before us, also in memory: the file can disappear.
    static BEFORE: Cell<bool> = const { Cell::new(false) };
    /// The copy that watches over this one while the bar is hidden.
    static WATCHER: RefCell<Option<std::process::Child>> = const { RefCell::new(None) };
    static BARS: RefCell<Vec<isize>> = Default::default();
}

fn windows_bars() -> Vec<HWND> {
    unsafe {
        let mut v: Vec<HWND> = FindWindowW(w!("Shell_TrayWnd"), None).into_iter().collect();
        let mut last = None;
        while let Ok(h) = FindWindowExW(None, last, w!("Shell_SecondaryTrayWnd"), None) {
            v.push(h);
            last = Some(h);
        }
        v
    }
}

fn data(h: HWND) -> APPBARDATA {
    APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: h, ..Default::default() }
}

/// Edge Windows' bar is on, and how thick it is in pixels.
pub fn place() -> Option<(u32, f32)> {
    unsafe {
        let h = FindWindowW(w!("Shell_TrayWnd"), None).ok()?;
        let mut d = data(h);
        if SHAppBarMessage(ABM_GETTASKBARPOS, &mut d) == 0 {
            return None;
        }
        let (w, h) = (d.rc.right - d.rc.left, d.rc.bottom - d.rc.top);
        Some((d.uEdge, w.min(h) as f32))
    }
}

pub fn hide() {
    if LEAVING.load(Relaxed) || crate::desk::DETACHED.load(Relaxed) || GUARD.with(|g| g.get()).is_some() {
        return;
    }
    unsafe {
        let Some(tray) = windows_bars().first().copied() else { return };
        let mut d = data(tray);
        let auto = SHAppBarMessage(ABM_GETSTATE, &mut d) & ABS_AUTOHIDE as usize != 0;
        // A file left by a crash holds the real state from before.
        remember(auto);
        BEFORE.set(velvet_core::load::<Before>(FILE).was_auto_hide);
        d.lParam = LPARAM(ABS_AUTOHIDE as isize);
        SHAppBarMessage(ABM_SETSTATE, &mut d);
    }
    keep_hidden();
    // Explorer brings it back when apps ask for attention, when it restarts...
    GUARD.with(|g| g.set(Some(window::timer(400, true, keep_hidden))));
    // If this program dies, another copy of it puts Windows' bar back.
    if let Ok(exe) = std::env::current_exe() {
        let auto = BEFORE.get().to_string();
        let child = std::process::Command::new(exe).args(["--guard", &std::process::id().to_string(), &auto]).spawn();
        WATCHER.with(|w| *w.borrow_mut() = child.ok());
    }
}

fn keep_hidden() {
    for h in windows_bars() {
        unsafe {
            if IsWindowVisible(h).as_bool() {
                let _ = ShowWindow(h, SW_HIDE);
            }
        }
    }
}

pub fn show() {
    if let Some(t) = GUARD.with(|g| g.take()) {
        window::stop_timer(t);
        remember(BEFORE.get());
        give_back();
        if let Some(mut w) = WATCHER.with(|w| w.borrow_mut().take()).filter(|_| !LEAVING.load(Relaxed)) {
            let _ = w.kill();
        }
    }
}

/// Writes how it was, unless it is already written.
fn remember(was_auto_hide: bool) {
    if !velvet_core::data_dir().join(FILE).exists() {
        let _ = velvet_core::save(FILE, &Before { was_auto_hide });
    }
}

/// The program ends: the bar goes back for good.
pub fn leave() {
    LEAVING.store(true, Relaxed);
    show();
    give_back();
}

/// Undoes `hide`, whoever did it. The bar is shown even if the file is gone: another copy may have taken it, and a
/// person without a taskbar has nothing to get it back with.
pub fn give_back() {
    if crate::desk::DETACHED.load(Relaxed) {
        return;
    }
    let path = velvet_core::data_dir().join(FILE);
    let before = path.exists().then(|| velvet_core::load::<Before>(FILE));
    for (i, h) in windows_bars().into_iter().enumerate() {
        unsafe {
            if let (0, Some(b)) = (i, &before) {
                let mut d = data(h);
                d.lParam = LPARAM(if b.was_auto_hide { ABS_AUTOHIDE as isize } else { 0 });
                SHAppBarMessage(ABM_SETSTATE, &mut d);
            }
            if !IsWindowVisible(h).as_bool() {
                let _ = ShowWindow(h, SW_SHOWNA);
            }
        }
    }
    let _ = std::fs::remove_file(path);
}

/// `velvet.exe --guard <pid> <auto>`: waits for that program to end, in order or not, and makes sure the bar is back.
pub fn guard(pid: u32, auto: bool) {
    let mut code = 1;
    unsafe {
        if let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            WaitForSingleObject(p, INFINITE);
            let _ = GetExitCodeProcess(p, &mut code);
        }
    }
    for i in 0..2 {
        std::thread::sleep(std::time::Duration::from_millis(1200));
        // An update or restart starts another copy, which takes over.
        if crate::pipe::ask(&serde_json::json!({ "do": "state" })).is_some() {
            return;
        }
        if code != 0 && i == 0 {
            remember(auto);
            crate::extra::put_back();
        }
        give_back();
    }
}

// ---------- Our own bars reserve their place like any other ----------

pub const CALLBACK: u32 = WM_APP + 7;

/// Reserves `size` pixels on that edge (0 left, 1 top, 2 right, 3 bottom) and returns the place Windows gives.
pub fn reserve(h: HWND, screen: Rect, edge: u32, size: f32) -> Rect {
    let mut d = data(h);
    d.uCallbackMessage = CALLBACK;
    d.uEdge = edge;
    let (l, t, r, b) = (screen.x as i32, screen.y as i32, screen.right() as i32, screen.bottom() as i32);
    d.rc = RECT { left: l, top: t, right: r, bottom: b };
    let n = size as i32;
    let cut = |rc: &mut RECT| match edge {
        0 => rc.right = rc.left + n,
        1 => rc.bottom = rc.top + n,
        2 => rc.left = rc.right - n,
        _ => rc.top = rc.bottom - n,
    };
    cut(&mut d.rc);
    if crate::desk::DETACHED.load(Relaxed) {
        return crate::monitors::from_win(&d.rc);
    }
    unsafe {
        let new = BARS.with(|b| {
            let mut b = b.borrow_mut();
            let new = !b.contains(&(h.0 as isize));
            if new {
                b.push(h.0 as isize);
            }
            new
        });
        if new {
            SHAppBarMessage(ABM_NEW, &mut d);
        }
        SHAppBarMessage(ABM_QUERYPOS, &mut d);
        cut(&mut d.rc);
        SHAppBarMessage(ABM_SETPOS, &mut d);
    }
    crate::monitors::from_win(&d.rc)
}

pub fn release(h: HWND) {
    if BARS.with(|b| {
        let mut b = b.borrow_mut();
        let had = b.contains(&(h.0 as isize));
        b.retain(|x| *x != h.0 as isize);
        had
    }) {
        unsafe { SHAppBarMessage(ABM_REMOVE, &mut data(h)) };
    }
}

static BUTTONS: std::sync::Mutex<Option<(Rect, Rect)>> = std::sync::Mutex::new(None);

/// Start and quick settings of Windows' bar, when it is the one in use. `look` asks again.
pub fn buttons() -> Option<(Rect, Rect)> {
    *BUTTONS.lock().unwrap()
}

/// Slow: for a worker.
pub fn look() {
    use windows::Win32::System::Com::*;
    use windows::Win32::UI::Accessibility::*;
    use windows::Win32::System::Variant::VARIANT;
    use windows_core::{BSTR, Result};
    let find = || -> Result<(Rect, Rect)> {
        unsafe {
            let tray = FindWindowW(w!("Shell_TrayWnd"), None)?;
            let ui: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
            let root = ui.ElementFromHandle(tray)?;
            let first = |p: UIA_PROPERTY_ID, v: &str| -> Result<Rect> {
                let c = ui.CreatePropertyCondition(p, &VARIANT::from(BSTR::from(v)))?;
                Ok(crate::monitors::from_win(&root.FindFirst(TreeScope_Descendants, &c)?.CurrentBoundingRectangle()?))
            };
            let start = first(UIA_AutomationIdPropertyId, "StartButton")?;
            let quick = first(UIA_ClassNamePropertyId, "SystemTray.OmniButtonCenter").or_else(|_| first(UIA_ClassNamePropertyId, "SystemTray.AccentButton")).unwrap_or_default();
            Ok((start, quick))
        }
    };
    // It sometimes stops answering for a while: keep the last known place then.
    if let Ok(b) = find() {
        *BUTTONS.lock().unwrap() = Some(b);
    }
}

pub fn forget_buttons() {
    *BUTTONS.lock().unwrap() = None;
}

/// Opens the hidden icons of Windows' notification area by pressing its own button, and brings them next to ours: Windows
/// puts them where its bar would be.
pub fn open_hidden_icons(place: crate::popup::Place) {
    use windows::Win32::System::Com::*;
    use windows::Win32::UI::Accessibility::*;
    use windows_core::{BSTR, Result};
    // Windows shows them without taking the keyboard, so our menus would not notice.
    crate::popup::close_all();
    let Some(mon) = crate::skin::monitor_at(place.anchor.cx(), place.anchor.cy()) else { return };
    crate::sys::spawn(move || {
        let press = || -> Result<()> {
            unsafe {
                let tray = FindWindowW(w!("Shell_TrayWnd"), None)?;
                let mut host = HWND::default();
                let mut child = None;
                while let Ok(c) = FindWindowExW(Some(tray), child, w!("Windows.UI.Composition.DesktopWindowContentBridge"), None) {
                    host = c;
                    child = Some(c);
                }
                let ui: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
                let root = ui.ElementFromHandle(if host.is_invalid() { tray } else { host })?;
                let what = ui.CreatePropertyCondition(UIA_ClassNamePropertyId, &windows::Win32::System::Variant::VARIANT::from(BSTR::from("SystemTray.NormalButton")))?;
                let b = root.FindFirst(TreeScope_Descendants, &what)?;
                b.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)?.Invoke()
            }
        };
        if let Err(e) = press() {
            return crate::log(&format!("iconos ocultos: {e}"));
        }
        // It slides into its place for a moment, so it is brought back until it stays.
        for _ in 0..40 {
            std::thread::sleep(std::time::Duration::from_millis(12));
            unsafe {
                let Ok(h) = FindWindowW(w!("TopLevelWindowForOverflowXamlIsland"), None) else { continue };
                let mut r = RECT::default();
                if !IsWindowVisible(h).as_bool() || GetWindowRect(h, &mut r).is_err() {
                    continue;
                }
                let to = crate::popup::locate(&place, (r.right - r.left) as f32, (r.bottom - r.top) as f32, mon.work, 1.0, 0.0);
                if (r.left, r.top) != (to.x as i32, to.y as i32) {
                    let _ = SetWindowPos(h, None, to.x as i32, to.y as i32, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
                }
            }
        }
    });
}

