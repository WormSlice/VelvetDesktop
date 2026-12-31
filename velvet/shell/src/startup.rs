//! Opening with Windows.
use std::path::Path;
use windows::Win32::System::Registry::*;
use windows_core::{HSTRING, w};

const RUN: windows_core::PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");

/// `exe` opens with the session, or nothing of ours does. The two names of 1.x go away.
pub fn set(exe: Option<&Path>) {
    unsafe {
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("Lively"));
        match exe {
            Some(p) => {
                let v = HSTRING::from(format!("\"{}\"", p.display()));
                let _ = RegSetKeyValueW(HKEY_CURRENT_USER, RUN, w!("Velvet Desktop"), REG_SZ.0, Some(v.as_ptr() as _), (v.len() as u32 + 1) * 2);
            }
            None => drop(RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("Velvet Desktop"))),
        }
    }
}
