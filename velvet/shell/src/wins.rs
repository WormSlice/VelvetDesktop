//! The windows of other programs.
use crate::monitors::from_win;
use std::path::PathBuf;
use velvet_gfx::Rect;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{BOOL, PWSTR};

pub fn class_of(h: HWND) -> String {
    let mut b = [0u16; 128];
    let n = unsafe { GetClassNameW(h, &mut b) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}

pub fn title_of(h: HWND) -> String {
    let mut b = [0u16; 512];
    let n = unsafe { GetWindowTextW(h, &mut b) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}

pub fn pid_of(h: HWND) -> u32 {
    let mut p = 0;
    unsafe { GetWindowThreadProcessId(h, Some(&mut p)) };
    p
}

pub fn exe_of_pid(pid: u32) -> Option<PathBuf> {
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut b = [0u16; 1024];
        let mut n = b.len() as u32;
        let r = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n);
        let _ = CloseHandle(p);
        r.ok()?;
        Some(String::from_utf16_lossy(&b[..n as usize]).into())
    }
}

pub fn exe_of(h: HWND) -> Option<PathBuf> {
    exe_of_pid(pid_of(h))
}

/// Hidden by Windows: other virtual desktops, suspended store apps.
pub fn is_cloaked(h: HWND) -> bool {
    let mut c = 0u32;
    unsafe {
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut c as *mut _ as _, 4);
    }
    c != 0
}

/// The visible edges, without the invisible border used to resize.
pub fn frame(h: HWND) -> Rect {
    let mut r = RECT::default();
    unsafe {
        if DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as _, size_of::<RECT>() as u32).is_err() {
            let _ = GetWindowRect(h, &mut r);
        }
    }
    from_win(&r)
}

const DESKTOP: [&str; 9] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "Windows.UI.Core.CoreWindow",
    "XamlExplorerHostIslandWindow",
    "TopLevelWindowForOverflowXamlIsland",
    "ForegroundStaging",
    "MultitaskingViewFrame",
];

/// A window of a program that hides part of the desktop.
pub fn is_app_window(h: HWND) -> bool {
    unsafe {
        if h.is_invalid() || !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() || pid_of(h) == GetCurrentProcessId() {
            return false;
        }
        let ex = GetWindowLongW(h, GWL_EXSTYLE) as u32;
        if ex & WS_EX_TRANSPARENT.0 != 0 || (ex & WS_EX_TOOLWINDOW.0 != 0 && ex & WS_EX_APPWINDOW.0 == 0) {
            return false;
        }
        !is_cloaked(h) && !DESKTOP.contains(&class_of(h).as_str())
    }
}

pub fn all() -> Vec<HWND> {
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> BOOL {
        unsafe { (*(out.0 as *mut Vec<HWND>)).push(h) };
        true.into()
    }
    let mut v: Vec<HWND> = vec![];
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut v as *mut _ as isize));
    }
    v
}

/// From front to back.
pub fn visible() -> Vec<HWND> {
    all().into_iter().filter(|h| is_app_window(*h)).collect()
}

/// Whether a program has the whole of its monitor (video, game).
pub fn fullscreen() -> Option<isize> {
    let h = unsafe { GetForegroundWindow() };
    // With a bar that hides, a maximized window fills the screen too. Films and games take their frame off.
    let framed = unsafe { IsZoomed(h).as_bool() && GetWindowLongW(h, GWL_STYLE) as u32 & WS_CAPTION.0 == WS_CAPTION.0 };
    if framed || !is_app_window(h) {
        return None;
    }
    let (m, f) = (crate::monitors::of_window(h), frame(h));
    crate::monitors::all().into_iter().find(|x| x.handle == m && x.rect.x >= f.x && x.rect.y >= f.y && x.rect.right() <= f.right() && x.rect.bottom() <= f.bottom()).map(|x| x.handle)
}
