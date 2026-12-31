use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Widgets of 2.x. The 1.x file (`desktop_widgets.json`) is left alone: those designs are retired.
pub const FILE: &str = "widgets.json";

/// A widget the user put on the desktop.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Placed {
    pub uid: u64,
    /// Which design ("clock.serif").
    pub id: String,
    /// Centre, as a share of the monitor (0..1): it stays in place when the resolution changes.
    pub x: f32,
    pub y: f32,
    pub monitor: usize,
    pub scale: f32,
    pub opacity: f32,
    pub rotation: f32,
    pub color: String,
    pub locked: bool,
    /// Options of its own: text, city, date, folder...
    pub options: BTreeMap<String, String>,
}

impl Default for Placed {
    fn default() -> Self {
        Placed {
            uid: 0,
            id: String::new(),
            x: 0.5,
            y: 0.5,
            monitor: 0,
            scale: 1.0,
            opacity: 1.0,
            rotation: 0.0,
            color: String::new(),
            locked: false,
            options: BTreeMap::new(),
        }
    }
}

impl Placed {
    pub fn opt(&self, key: &str) -> &str {
        self.options.get(key).map(|s| s.as_str()).unwrap_or("")
    }
}

pub fn load() -> Vec<Placed> {
    crate::load(FILE)
}

pub fn save(w: &[Placed]) {
    let _ = crate::save(FILE, &w);
}

/// A new id, unique among `have`.
pub fn next_uid(have: &[Placed]) -> u64 {
    have.iter().map(|w| w.uid).max().unwrap_or(0) + 1
}
