use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Which wallpaper each monitor shows. Same file as 1.x.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Entry {
    #[serde(rename = "LivelyScreen")]
    pub screen: Screen,
    #[serde(rename = "LivelyInfoPath")]
    pub wallpaper: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Screen {
    pub device_id: String,
    pub device_name: String,
    pub index: i32,
    pub is_primary: bool,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

pub const FILE: &str = "WallpaperLayout.json";
pub const SCREENSAVER: &str = "ScreenSaverLayout.json";

pub fn load() -> Vec<Entry> {
    crate::load(FILE)
}

pub fn save(l: &[Entry]) {
    let _ = crate::save(FILE, &l);
}

/// Finds a monitor's wallpaper: by its id, then by name, then the first one for the primary monitor.
pub fn find<'a>(l: &'a [Entry], device_id: &str, name: &str, primary: bool) -> Option<&'a Entry> {
    l.iter()
        .find(|e| !device_id.is_empty() && e.screen.device_id.eq_ignore_ascii_case(device_id))
        .or_else(|| l.iter().find(|e| e.screen.device_name == name))
        .or_else(|| l.iter().find(|e| primary && e.screen.is_primary))
}
