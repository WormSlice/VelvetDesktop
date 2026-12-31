use serde::{Deserialize, Serialize};

pub const FILE: &str = "island.json";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Island {
    pub enabled: bool,
    /// The pods touch the island and each other, as one bar.
    pub joined: bool,
    pub theme: String,
    pub color: String,
    pub keep_on_fullscreen: bool,
    pub glass_opacity: i32,
    /// both, island, windows.
    pub notifications_mode: String,
    pub setup_done: bool,
    /// Tucked away by the person; only its handle stays.
    pub hidden: bool,
    pub pods: Vec<Pod>,
}

impl Default for Island {
    fn default() -> Self {
        Island {
            enabled: false,
            joined: false,
            theme: "negro".into(),
            color: "#7A5CFF".into(),
            keep_on_fullscreen: false,
            glass_opacity: 40,
            notifications_mode: "both".into(),
            setup_done: false,
            hidden: false,
            pods: vec![],
        }
    }
}

/// A small bubble at one side of the island.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Pod {
    pub id: String,
    /// left, right.
    pub side: String,
    /// apps, music, photo ("whatsapp" of 1.x is kept in the file but not shown).
    #[serde(rename = "Type")]
    pub kind: String,
    pub title: Option<String>,
    pub apps: Vec<PodApp>,
    pub folder: Option<String>,
    pub photo: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct PodApp {
    pub id: String,
    pub name: Option<String>,
    pub icon: Option<String>,
}

impl Island {
    pub const MAX_APPS: usize = 9;
    pub fn load() -> Island {
        crate::load(FILE)
    }
    pub fn save(&self) {
        let _ = crate::save(FILE, self);
    }
}
