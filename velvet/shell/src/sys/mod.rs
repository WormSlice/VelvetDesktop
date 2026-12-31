//! Everything asked of Windows. Slow questions run on workers, which hand the answer over with `window::post`.
pub mod audio;
pub mod brightness;
pub mod files;
pub mod http;
pub mod music;
pub mod net;
pub mod notes;
pub mod pc;
pub mod user;
pub mod weather;

use crate::world::Topic;

pub fn start() {
    audio::start();
    music::start();
    net::start();
}

/// A topic began or stopped being shown.
pub fn needs_changed(t: Topic) {
    match t {
        Topic::Bands | Topic::Music => audio::listen(),
        Topic::Pc => pc::sample(),
        Topic::Weather => weather::check(),
        _ => {}
    }
}

/// Runs `f` in a worker with COM ready.
pub fn spawn(f: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || {
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
        }
        f();
    });
}

/// One of the person's folders.
pub fn folder(id: &windows_core::GUID) -> Option<std::path::PathBuf> {
    use windows::Win32::UI::Shell::{KF_FLAG_DEFAULT, SHGetKnownFolderPath};
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string().ok();
        windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as _));
        s.map(Into::into)
    }
}
