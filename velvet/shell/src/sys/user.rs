//! The person: name and picture of the account, and turning the PC off.
use std::sync::OnceLock;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Security::Authentication::Identity::{GetUserNameExW, NameDisplay};
use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser};
use windows::Win32::System::Power::SetSuspendState;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows_core::{HSTRING, PWSTR};

/// A text value of the registry.
pub fn reg(root: HKEY, key: &str, name: &str) -> Option<String> {
    let mut b = [0u16; 1024];
    let mut n = size_of_val(&b) as u32;
    unsafe { RegGetValueW(root, &HSTRING::from(key), &HSTRING::from(name), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)) }.ok().ok()?;
    Some(String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1)]))
}

pub fn reg_number(root: HKEY, key: &str, name: &str) -> Option<u32> {
    let (mut v, mut n) = (0u32, 4u32);
    unsafe { RegGetValueW(root, &HSTRING::from(key), &HSTRING::from(name), RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as _), Some(&mut n)) }.ok().ok()?;
    Some(v)
}

pub fn name() -> &'static str {
    static NAME: OnceLock<String> = OnceLock::new();
    // Nobody's name in the pictures for review and for the README.
    if crate::desk::DETACHED.load(std::sync::atomic::Ordering::Relaxed) {
        return "Alex";
    }
    NAME.get_or_init(|| unsafe {
        let mut b = [0u16; 256];
        let mut n = b.len() as u32;
        if GetUserNameExW(NameDisplay, Some(PWSTR(b.as_mut_ptr())), &mut n) != 0 && n > 0 {
            return String::from_utf16_lossy(&b[..n as usize]);
        }
        std::env::var("USERNAME").unwrap_or_default()
    })
}

/// File of the account's picture.
pub fn picture() -> Option<&'static str> {
    static FILE: OnceLock<Option<String>> = OnceLock::new();
    FILE.get_or_init(|| {
        let key = format!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\AccountPicture\\Users\\{}", sid()?);
        ["Image208", "Image240", "Image192", "Image96"].iter().find_map(|n| reg(HKEY_LOCAL_MACHINE, &key, n).filter(|f| std::path::Path::new(f).exists()))
    })
    .as_deref()
}

fn sid() -> Option<String> {
    unsafe {
        let mut t = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut t).ok()?;
        // Aligned for TOKEN_USER, which starts with a pointer.
        let mut b = [0u64; 32];
        let mut n = 0;
        let r = GetTokenInformation(t, TokenUser, Some(b.as_mut_ptr() as _), size_of_val(&b) as u32, &mut n);
        let _ = windows::Win32::Foundation::CloseHandle(t);
        r.ok()?;
        let mut s = PWSTR::null();
        ConvertSidToStringSidW((*(b.as_ptr() as *const TOKEN_USER)).User.Sid, &mut s).ok()?;
        let out = s.to_string().ok();
        windows::Win32::Foundation::LocalFree(Some(windows::Win32::Foundation::HLOCAL(s.0 as _)));
        out
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Power {
    Lock,
    Sleep,
    SignOut,
    Restart,
    Off,
}

pub const POWER: [(Power, &str, &str); 5] = [
    (Power::Lock, "\u{E72E}", "Bloquear"),
    (Power::Sleep, "\u{E708}", "Suspender"),
    (Power::SignOut, "\u{F3B1}", "Cerrar sesión"),
    (Power::Restart, "\u{E777}", "Reiniciar"),
    (Power::Off, "\u{E7E8}", "Apagar"),
];

pub fn power(p: Power) {
    unsafe {
        match p {
            Power::Lock => {
                let _ = LockWorkStation();
            }
            // On its own thread: it answers when the PC wakes up.
            Power::Sleep => super::spawn(|| {
                let _ = SetSuspendState(0, 0, 0);
            }),
            // Windows' own tool asks the open programs to save.
            Power::SignOut => crate::run_hidden("shutdown.exe", "/l"),
            Power::Restart => crate::run_hidden("shutdown.exe", "/r /t 0"),
            Power::Off => crate::run_hidden("shutdown.exe", "/s /t 0"),
        }
    }
}
