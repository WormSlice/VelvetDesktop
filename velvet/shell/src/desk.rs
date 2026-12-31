//! The layer behind the desktop icons, where wallpapers live. Only documented windows and messages: nothing is
//! loaded into Explorer.
use std::sync::atomic::{AtomicBool, Ordering};
use velvet_gfx::Rect;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::MapWindowPoints;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{BOOL, w};

/// Tests run without touching the real desktop.
pub static DETACHED: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug)]
pub struct Layer {
    pub progman: HWND,
    pub icons: HWND,
    pub worker: HWND,
    /// Windows 11 24H2 and later: the icons are a transparent child of Progman and the wallpaper goes right under them.
    pub raised: bool,
}

pub fn find_child(parent: Option<HWND>, after: Option<HWND>, class: windows_core::PCWSTR) -> HWND {
    unsafe { FindWindowExW(parent, after, class, None).unwrap_or_default() }
}

impl Layer {
    pub fn find() -> Option<Layer> {
        if DETACHED.load(Ordering::Relaxed) {
            return None;
        }
        unsafe {
            let progman = FindWindowW(w!("Progman"), None).ok()?;
            let raised = GetWindowLongW(progman, GWL_EXSTYLE) as u32 & WS_EX_NOREDIRECTIONBITMAP.0 != 0;
            // Asks Progman to put a WorkerW behind the icons; harmless if it is already there.
            SendMessageTimeoutW(progman, 0x052C, WPARAM(0xD), LPARAM(1), SMTO_NORMAL, 1000, None);
            let mut found = (HWND::default(), HWND::default());
            unsafe extern "system" fn each(h: HWND, out: LPARAM) -> BOOL {
                unsafe {
                    let icons = find_child(Some(h), None, w!("SHELLDLL_DefView"));
                    if !icons.is_invalid() {
                        *(out.0 as *mut (HWND, HWND)) = (icons, find_child(None, Some(h), w!("WorkerW")));
                    }
                    true.into()
                }
            }
            let _ = EnumWindows(Some(each), LPARAM(&mut found as *mut _ as isize));
            let (icons, mut worker) = found;
            if raised || worker.is_invalid() {
                worker = find_child(Some(progman), None, w!("WorkerW"));
            }
            if worker.is_invalid() {
                worker = progman;
            }
            Some(Layer { progman, icons, worker, raised })
        }
    }

    /// Whether Explorer still has these windows (it makes new ones when it restarts).
    pub fn alive(&self) -> bool {
        unsafe { IsWindow(Some(self.progman)).as_bool() && IsWindow(Some(self.worker)).as_bool() && IsWindow(Some(self.icons)).as_bool() }
    }

    /// Puts a window behind the icons, covering `r` (screen pixels).
    pub fn attach(&self, h: HWND, r: Rect) {
        unsafe {
            let parent = if self.raised { self.progman } else { self.worker };
            let style = GetWindowLongW(h, GWL_STYLE) as u32;
            SetWindowLongW(h, GWL_STYLE, ((style & !WS_POPUP.0) | WS_CHILD.0) as i32);
            if self.raised {
                let ex = GetWindowLongW(h, GWL_EXSTYLE) as u32;
                SetWindowLongW(h, GWL_EXSTYLE, (ex | WS_EX_LAYERED.0) as i32);
                let _ = SetLayeredWindowAttributes(h, COLORREF(0), 255, LWA_ALPHA);
            }
            let _ = SetParent(h, Some(parent));
            self.place(h, r);
        }
    }

    pub fn place(&self, h: HWND, r: Rect) {
        unsafe {
            let parent = if self.raised { self.progman } else { self.worker };
            let mut p = [POINT { x: r.x as i32, y: r.y as i32 }];
            MapWindowPoints(None, Some(parent), &mut p);
            let over = if self.raised { Some(self.icons) } else { Some(HWND_BOTTOM) };
            let _ = SetWindowPos(h, over, p[0].x, p[0].y, r.w as i32, r.h as i32, SWP_NOACTIVATE);
            self.order();
        }
    }

    /// Windows' own wallpaper stays under ours.
    pub fn order(&self) {
        if self.raised && self.worker != self.progman {
            unsafe {
                let _ = SetWindowPos(self.worker, Some(HWND_BOTTOM), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
    }
}

/// Paints Windows' own wallpaper again over whatever we left there.
pub fn restore() {
    unsafe {
        let _ = SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, None, SPIF_UPDATEINIFILE);
    }
}
