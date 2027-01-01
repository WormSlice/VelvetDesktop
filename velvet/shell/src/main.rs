#![windows_subsystem = "windows"]
use serde_json::json;
use velvet_shell::{desk, log, main_loop, open_app, pipe};
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
use windows::Win32::System::Threading::{CreateMutexW, OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE, WaitForSingleObject};
use windows_core::HSTRING;

/// The running copy. Tests with their own data are apart.
fn name() -> HSTRING {
    HSTRING::from(format!("VelvetDesktop{:x}", std::env::var("VELVET_DATA").map(velvet_gfx::ui::id).unwrap_or(0)))
}

/// velvet.exe [--quit | --next | --pause | --screensaver | --state | --set <wallpaper> | --open <start, control or search>] [--test]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [a, pid, auto] = &args[..]
        && a == "--guard"
    {
        return velvet_shell::taskbar::guard(pid.parse().unwrap_or(0), auto == "true");
    }
    let has = |a: &str| args.iter().any(|x| x == a);
    let order = if has("--quit") {
        Some(json!({ "do": "quit" }))
    } else if has("--next") {
        Some(json!({ "do": "next" }))
    } else if has("--pause") {
        Some(json!({ "do": "pause" }))
    } else if has("--screensaver") {
        Some(json!({ "do": "screensaver" }))
    } else if has("--state") {
        Some(json!({ "do": "state" }))
    } else {
        let after = |a: &str| args.iter().position(|x| x == a).and_then(|i| args.get(i + 1));
        after("--set").map(|w| json!({ "do": "wallpaper", "key": w })).or_else(|| after("--open").map(|w| json!({ "do": "open", "what": w })))
    };
    if let Some(o) = order {
        unsafe {
            let _ = windows::Win32::System::Console::AttachConsole(windows::Win32::System::Console::ATTACH_PARENT_PROCESS);
        }
        match pipe::ask(&o) {
            Some(a) => println!("{a}"),
            None => eprintln!("Velvet Desktop no está abierto"),
        }
        if has("--quit") {
            // Whoever asks (the installer) needs its files free.
            unsafe {
                if let Ok(m) = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, &name()) {
                    WaitForSingleObject(m, 15_000);
                }
                // Its guard follows at once.
                std::thread::sleep(std::time::Duration::from_millis(400));
            }
        }
        return;
    }
    // Only one at a time (tests with their own data apart). `--wait`: the previous one is on its way out.
    let first = unsafe {
        let m = CreateMutexW(None, true, &name());
        match m {
            Ok(m) if GetLastError() == ERROR_ALREADY_EXISTS => has("--wait") && WaitForSingleObject(m, 15_000).0 != 258,
            _ => true,
        }
    };
    if !first {
        return open_app("");
    }
    if has("--test") {
        desk::DETACHED.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    std::panic::set_hook(Box::new(|i| log(&format!("fallo: {i}"))));
    if let Err(e) = main_loop() {
        log(&format!("no arranca: {e}"));
    }
}
