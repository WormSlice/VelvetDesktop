use serde::{Serialize, de::DeserializeOwned};
use std::path::{Path, PathBuf};

/// `%LOCALAPPDATA%\Lively Wallpaper` (kept from 1.x). `VELVET_DATA` points tests somewhere else.
pub fn data_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("VELVET_DATA") {
        return d.into();
    }
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Lively Wallpaper")
}

pub fn read(path: &Path) -> Option<String> {
    let s = std::fs::read_to_string(path).ok()?;
    Some(s.trim_start_matches('\u{feff}').to_owned())
}

/// Reads `name` from the data folder; anything missing or broken gives the default.
pub fn load<T: DeserializeOwned + Default>(name: &str) -> T {
    let path = data_dir().join(name);
    let Some(s) = read(&path) else { return T::default() };
    match serde_json::from_str(&s) {
        Ok(v) => v,
        Err(e) => {
            // Never overwrite something we could not understand: keep a copy before the next save.
            eprintln!("{name}: {e}");
            let _ = std::fs::copy(&path, path.with_extension("bad.json"));
            T::default()
        }
    }
}

pub fn save<T: Serialize>(name: &str, v: &T) -> std::io::Result<()> {
    write(&data_dir().join(name), &serde_json::to_string_pretty(v)?)
}

/// Writes to a side file first, so a crash never leaves half a file.
pub fn write(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = path.with_extension(format!("tmp{}", std::process::id()));
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)
}
