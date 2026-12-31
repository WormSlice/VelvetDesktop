//! Orders for the running program: one JSON object per line, one answer per line. The app window and the command line
//! use it. Only the same user can open it.
use std::io::{BufRead, BufReader, Read, Write};
use std::fs::File;
use std::os::windows::io::FromRawHandle;
use std::sync::mpsc::channel;
use std::time::Duration;
use serde_json::{Value, json};
use velvet_gfx::window::post;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Pipes::*;
use windows_core::HSTRING;

fn name() -> String {
    // Tests with their own data talk through their own pipe.
    match std::env::var("VELVET_DATA") {
        Ok(d) => format!("{}-{:x}", velvet_core::PIPE, velvet_gfx::ui::id(d)),
        Err(_) => velvet_core::PIPE.into(),
    }
}

/// Listens; each order runs on the interface thread through `handle`.
pub fn serve(handle: fn(Value) -> Value) {
    std::thread::spawn(move || {
        let name = HSTRING::from(name());
        loop {
            // The default security of a pipe lets only this user (and the system) write to it.
            let h = unsafe {
                CreateNamedPipeW(
                    &name,
                    PIPE_ACCESS_DUPLEX,
                    PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                    PIPE_UNLIMITED_INSTANCES,
                    64 * 1024,
                    64 * 1024,
                    0,
                    None,
                )
            };
            if h.is_invalid() {
                std::thread::sleep(Duration::from_secs(1));
                continue;
            }
            let ok = unsafe { ConnectNamedPipe(h, None) };
            if ok.is_err() && unsafe { GetLastError() } != ERROR_PIPE_CONNECTED {
                unsafe {
                    let _ = CloseHandle(h);
                }
                continue;
            }
            let f = unsafe { File::from_raw_handle(h.0) };
            std::thread::spawn(move || {
                let Ok(mut out) = f.try_clone() else { return };
                let mut lines = BufReader::new(f);
                loop {
                    let mut line = String::new();
                    // Nobody needs an order longer than a megabyte.
                    match lines.by_ref().take(1 << 20).read_line(&mut line) {
                        Ok(n) if n > 0 => {}
                        _ => return,
                    }
                    let Ok(v) = serde_json::from_str::<Value>(&line) else { return };
                    let (tx, rx) = channel();
                    post(move || {
                        let _ = tx.send(handle(v));
                    });
                    let answer = rx.recv_timeout(Duration::from_secs(20)).unwrap_or(json!({ "error": "sin respuesta" }));
                    if writeln!(out, "{answer}").is_err() {
                        return;
                    }
                }
            });
        }
    });
}

/// Sends one order to the running program. None if it is not running.
pub fn ask(order: &Value) -> Option<Value> {
    for _ in 0..20 {
        match File::options().read(true).write(true).open(name()) {
            Ok(mut f) => {
                writeln!(f, "{order}").ok()?;
                let mut line = String::new();
                BufReader::new(f).read_line(&mut line).ok()?;
                return serde_json::from_str(&line).ok();
            }
            Err(e) if e.raw_os_error() == Some(ERROR_PIPE_BUSY.0 as i32) => std::thread::sleep(Duration::from_millis(50)),
            Err(_) => return None,
        }
    }
    None
}
