use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const FILE: &str = "wallpaper_options.json";

/// How the user tuned one wallpaper. Zero everywhere = as it is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Adjust {
    /// -1..1
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
    /// Turns of the colour wheel, -0.5..0.5.
    pub hue: f32,
    /// 0..1
    pub blur: f32,
    pub speed: f32,
    /// 0..1, times the general volume.
    pub volume: f32,
    /// `settings::scaler`, or -1 to use the general one.
    pub scaling: i32,
}

impl Default for Adjust {
    fn default() -> Self {
        Adjust { brightness: 0.0, contrast: 0.0, saturation: 0.0, hue: 0.0, blur: 0.0, speed: 1.0, volume: 1.0, scaling: -1 }
    }
}

impl Adjust {
    pub fn of(key: &str) -> Adjust {
        all().remove(key).unwrap_or_default()
    }
    pub fn save(key: &str, a: Adjust) {
        let mut m = all();
        if a == Adjust::default() {
            m.remove(key);
        } else {
            m.insert(key.into(), a);
        }
        let _ = crate::save(FILE, &m);
    }
}

fn all() -> BTreeMap<String, Adjust> {
    crate::load(FILE)
}
