//! The icon next to the clock.
use std::cell::RefCell;
use velvet_gfx::window;
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::RegisterPowerSettingNotification;
use windows::Win32::System::SystemServices::{GUID_ACDC_POWER_SOURCE, GUID_BATTERY_PERCENTAGE_REMAINING};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{HSTRING, PCWSTR, w};

const CALLBACK: u32 = WM_APP + 1;

thread_local! {
    static ICON: RefCell<Option<NOTIFYICONDATAW>> = const { RefCell::new(None) };
    static REBORN: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Also the window that hears about the session, the power and the end of Windows.
pub fn start(show: bool) {
    unsafe {
        let Ok(module) = GetModuleHandleW(None) else { return };
        let wc = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: module.into(), lpszClassName: w!("VelvetTray"), ..Default::default() };
        RegisterClassW(&wc);
        let Ok(h) = CreateWindowExW(WS_EX_TOOLWINDOW, w!("VelvetTray"), w!("Velvet Desktop"), WS_POPUP, 0, 0, 0, 0, None, None, Some(module.into()), None) else {
            return;
        };
        // Explorer restarted: the icon has to be added again.
        REBORN.with(|r| r.set(RegisterWindowMessageW(w!("TaskbarCreated"))));
        let _ = windows::Win32::System::RemoteDesktop::WTSRegisterSessionNotification(h, 0);
        for what in [&GUID_BATTERY_PERCENTAGE_REMAINING, &GUID_ACDC_POWER_SOURCE] {
            let _ = RegisterPowerSettingNotification(h.into(), what, DEVICE_NOTIFY_WINDOW_HANDLE);
        }
        crate::sys::pc::power_changed();
        let mut d = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: h,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP,
            uCallbackMessage: CALLBACK,
            hIcon: LoadIconW(Some(module.into()), PCWSTR(1 as _)).or_else(|_| LoadIconW(None, IDI_APPLICATION)).unwrap_or_default(),
            ..Default::default()
        };
        for (a, b) in d.szTip.iter_mut().zip("Velvet Desktop".encode_utf16()) {
            *a = b;
        }
        d.Anonymous.uVersion = NOTIFYICON_VERSION_4;
        ICON.with(|i| *i.borrow_mut() = Some(d));
        if show {
            set(true);
        }
    }
}

pub fn set(on: bool) {
    ICON.with(|i| {
        if let Some(d) = &*i.borrow() {
            unsafe {
                let _ = Shell_NotifyIconW(if on { NIM_ADD } else { NIM_DELETE }, d);
                if on {
                    let _ = Shell_NotifyIconW(NIM_SETVERSION, d);
                }
            }
        }
    });
}

/// Windows notification with the app's name.
pub fn tell(title: &str, text: &str) {
    ICON.with(|i| {
        if let Some(d) = &*i.borrow() {
            let mut d = *d;
            d.uFlags = NIF_INFO;
            d.dwInfoFlags = NIIF_USER;
            for (a, b) in d.szInfoTitle.iter_mut().take(63).zip(title.encode_utf16()) {
                *a = b;
            }
            for (a, b) in d.szInfo.iter_mut().take(255).zip(text.encode_utf16()) {
                *a = b;
            }
            unsafe {
                let _ = Shell_NotifyIconW(NIM_MODIFY, &d);
            }
        }
    });
}

/// A native menu at the pointer. `None` = a line. Returns the position chosen.
pub fn menu(items: &[Option<(&str, bool)>]) -> Option<usize> {
    unsafe {
        let m = CreatePopupMenu().ok()?;
        for (i, it) in items.iter().enumerate() {
            let _ = match it {
                Some((t, checked)) => AppendMenuW(m, if *checked { MF_STRING | MF_CHECKED } else { MF_STRING }, i + 1, &HSTRING::from(*t)),
                None => AppendMenuW(m, MF_SEPARATOR, 0, None),
            };
        }
        let h = ICON.with(|i| i.borrow().as_ref().map(|d| d.hWnd))?;
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        // Without this the menu would not close when clicking elsewhere.
        let _ = SetForegroundWindow(h);
        let r = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, p.x, p.y, None, h, None);
        let _ = DestroyMenu(m);
        (r.0 > 0).then(|| r.0 as usize - 1)
    }
}

fn show_menu() {
    let paused = crate::rules::is_paused();
    let items = [
        Some(("Abrir Velvet Desktop", false)),
        Some(("Cambiar de fondo", false)),
        Some((if paused { "Reanudar el fondo" } else { "Pausar el fondo" }, false)),
        None,
        Some(("Buscar actualizaciones", false)),
        Some(("Salir", false)),
    ];
    match menu(&items) {
        Some(0) => crate::open_app(""),
        Some(1) => crate::next_wallpaper(),
        Some(2) => {
            crate::rules::toggle();
        }
        Some(4) => crate::open_app("updates"),
        Some(5) => crate::shutdown(),
        _ => {}
    }
}

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    const WTS_SESSION_LOCK: usize = 7;
    const WTS_SESSION_UNLOCK: usize = 8;
    match m {
        WM_POWERBROADCAST => {
            crate::sys::pc::power_changed();
            return LRESULT(1);
        }
        CALLBACK => match (l.0 & 0xFFFF) as u32 {
            WM_CONTEXTMENU => {
                window::post(show_menu);
            }
            NIN_SELECT => window::post(|| crate::open_app("")),
            NIN_BALLOONUSERCLICK => window::post(|| crate::open_app("updates")),
            _ => {}
        },
        WM_WTSSESSION_CHANGE => match w.0 {
            WTS_SESSION_LOCK => crate::rules::set_locked(true),
            WTS_SESSION_UNLOCK => crate::rules::set_locked(false),
            _ => {}
        },
        WM_ENDSESSION if w.0 != 0 => crate::shutdown(),
        _ if m != 0 && m == REBORN.with(|r| r.get()) => {
            window::post(|| {
                if velvet_core::settings::Settings::load().tray_icon {
                    set(true);
                }
                crate::explorer_restarted();
            });
        }
        _ => {}
    }
    unsafe { DefWindowProcW(h, m, w, l) }
}
