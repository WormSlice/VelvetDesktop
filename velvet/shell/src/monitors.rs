//! The screens, in physical pixels.
use velvet_gfx::{Rect, rect};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{EDD_GET_DEVICE_INTERFACE_NAME, MONITORINFOF_PRIMARY};
use windows_core::{BOOL, PCWSTR};

#[derive(Clone, Debug, PartialEq)]
pub struct Monitor {
    pub handle: isize,
    /// `\\.\DISPLAY1`
    pub name: String,
    /// Stays the same when the cable moves to another port of the same screen.
    pub id: String,
    pub rect: Rect,
    /// Without the taskbars.
    pub work: Rect,
    pub scale: f32,
    pub primary: bool,
}

pub fn from_win(r: &RECT) -> Rect {
    rect(r.left as f32, r.top as f32, (r.right - r.left) as f32, (r.bottom - r.top) as f32)
}

fn text(w: &[u16]) -> String {
    String::from_utf16_lossy(&w[..w.iter().position(|c| *c == 0).unwrap_or(w.len())])
}

/// Primary first, then left to right.
pub fn all() -> Vec<Monitor> {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, out: LPARAM) -> BOOL {
        unsafe {
            let out = &mut *(out.0 as *mut Vec<Monitor>);
            let mut i = MONITORINFOEXW::default();
            i.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
            if GetMonitorInfoW(m, &mut i as *mut _ as _).as_bool() {
                let mut d = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
                let id = EnumDisplayDevicesW(PCWSTR(i.szDevice.as_ptr()), 0, &mut d, EDD_GET_DEVICE_INTERFACE_NAME).as_bool();
                let (mut x, mut y) = (96, 96);
                let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
                out.push(Monitor {
                    handle: m.0 as isize,
                    name: text(&i.szDevice),
                    id: if id { text(&d.DeviceID) } else { String::new() },
                    rect: from_win(&i.monitorInfo.rcMonitor),
                    work: from_win(&i.monitorInfo.rcWork),
                    scale: x as f32 / 96.0,
                    primary: i.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
                });
            }
            true.into()
        }
    }
    let mut v: Vec<Monitor> = vec![];
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&mut v as *mut _ as isize));
    }
    v.sort_by_key(|m| (!m.primary, m.rect.x as i32, m.rect.y as i32));
    v
}

pub fn of_window(h: HWND) -> isize {
    unsafe { MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST).0 as isize }
}
