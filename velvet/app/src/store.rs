//! Everything the person chose, in memory: pages change it here and it goes to disk, and to the desktop, a moment later.
use crate::kit;
use serde_json::{Value, json};
use std::time::{Duration, Instant};
use velvet_core::adjust::Adjust;
use velvet_core::island::Island;
use velvet_core::mods::{self, Mod};
use velvet_core::settings::{AppRule, Performance, Settings};
use velvet_core::widgets::Placed;
use velvet_gfx::Ui;

pub const SETTINGS: u8 = 1;
pub const MODS: u8 = 2;
pub const ISLAND: u8 = 4;
pub const PERFORMANCE: u8 = 8;
pub const RULES: u8 = 16;

const RULES_FILE: &str = "AppRules.json";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Screen {
    pub id: String,
    pub primary: bool,
    /// Key and title of what it shows.
    pub wallpaper: String,
    pub title: String,
}

#[derive(Default)]
pub struct Store {
    pub settings: Settings,
    pub mods: Vec<Mod>,
    pub island: Island,
    pub performance: Performance,
    pub rules: Vec<AppRule>,
    pub adjust: Adjust,
    pub screens: Vec<Screen>,
    pub widgets: Vec<Placed>,
    pub paused: bool,
    /// The program of the desktop answers.
    pub running: bool,
    dirty: u8,
    tuned: bool,
    due: Option<Instant>,
}

impl Store {
    pub fn load() -> Store {
        let mut s = Store::default();
        s.read();
        // Until the desktop answers, what the file says.
        s.screens = velvet_core::layout::load().iter().map(|e| Screen { id: e.screen.device_id.clone(), primary: e.screen.is_primary, wallpaper: e.wallpaper.clone(), title: String::new() }).collect();
        s.adjust = Adjust::of(&s.wallpaper());
        s.widgets = velvet_core::widgets::load();
        s
    }

    fn read(&mut self) {
        self.settings = Settings::load();
        self.mods = mods::load();
        self.island = Island::load();
        self.performance = Performance::load();
        self.rules = velvet_core::load(RULES_FILE);
    }

    /// Someone else may have changed the files while the window was behind.
    pub fn reload(&mut self) {
        if self.dirty == 0 {
            self.read();
        }
        self.refresh();
    }

    /// Asks the desktop how it is.
    pub fn refresh(&mut self) {
        kit::ask(json!({ "do": "state" }), |a| {
            kit::later(move |app| app.store.hear(a));
        });
        kit::ask(json!({ "do": "widgets" }), |a| {
            if let Some(v) = a.and_then(|a| serde_json::from_value(a["widgets"].clone()).ok()) {
                kit::later(move |app| app.store.widgets = v);
            }
        });
    }

    fn hear(&mut self, a: Option<Value>) {
        self.running = a.is_some();
        let Some(a) = a else { return };
        self.paused = a["paused"] == true;
        let text = |v: &Value, k: &str| v[k].as_str().unwrap_or("").to_owned();
        let was = self.wallpaper();
        self.screens = a["monitors"].as_array().map(|v| v.iter().map(|m| Screen { id: text(m, "id"), primary: m["primary"] == true, wallpaper: text(m, "wallpaper"), title: text(m, "title") }).collect()).unwrap_or_default();
        if self.wallpaper() != was {
            self.adjust = Adjust::of(&self.wallpaper());
        }
    }

    /// What the main screen shows.
    pub fn wallpaper(&self) -> String {
        self.screens.iter().find(|s| s.primary).or(self.screens.first()).map(|s| s.wallpaper.clone()).unwrap_or_default()
    }

    /// Puts it on one screen, or on all.
    pub fn show(&mut self, key: &str, title: &str, screen: Option<String>) {
        self.save_adjust();
        for s in self.screens.iter_mut().filter(|s| screen.as_ref().is_none_or(|id| *id == s.id)) {
            (s.wallpaper, s.title) = (key.into(), title.into());
        }
        self.adjust = Adjust::of(&self.wallpaper());
        kit::tell(json!({ "do": "wallpaper", "key": key, "monitor": screen }));
    }

    /// All the widgets of the desktop at once.
    pub fn set_widgets(&mut self, list: Vec<Placed>) {
        kit::tell(json!({ "do": "widgets-set", "list": list }));
        self.widgets = list;
        self.refresh();
    }

    pub fn of(&self, id: &str) -> Mod {
        self.mods.iter().find(|m| m.id == id).cloned().unwrap_or_default()
    }

    pub fn change(&mut self, id: &str, f: impl FnOnce(&mut Mod)) {
        if let Some(m) = self.mods.iter_mut().find(|m| m.id == id) {
            f(m);
        }
        // Two interfaces that take the whole desktop cannot live together.
        let on = |m: &Mod| m.is_enabled && mods::info_of(&m.id).is_some_and(|i| i.exclusive);
        if self.mods.iter().any(|m| m.id == id && on(m)) {
            self.mods.iter_mut().filter(|m| m.id != id && on(m)).for_each(|m| m.is_enabled = false);
        }
        self.touch(MODS);
    }

    /// Something changed: it is kept when the person stops moving it.
    pub fn touch(&mut self, what: u8) {
        self.dirty |= what;
        self.due = Some(Instant::now() + Duration::from_millis(260));
    }

    pub fn tune(&mut self, a: Adjust) {
        self.adjust = a;
        self.tuned = true;
        // The desktop shows it almost at once.
        self.due = Some(self.due.unwrap_or(Instant::now() + Duration::from_millis(70)));
    }

    fn save_adjust(&mut self) {
        if std::mem::take(&mut self.tuned) {
            Adjust::save(&self.wallpaper(), self.adjust);
            kit::tell(json!({ "do": "adjust" }));
        }
    }

    pub fn tick(&mut self, ui: &mut Ui) {
        let Some(d) = self.due else { return };
        let left = d.saturating_duration_since(Instant::now()).as_secs_f32();
        if left > 0.0 {
            return ui.after(left + 0.005);
        }
        self.flush();
    }

    pub fn flush(&mut self) {
        self.due = None;
        self.save_adjust();
        let d = std::mem::take(&mut self.dirty);
        if d == 0 {
            return;
        }
        if d & SETTINGS != 0 {
            self.settings.save();
        }
        if d & MODS != 0 {
            mods::save(&self.mods);
        }
        if d & ISLAND != 0 {
            self.island.save();
        }
        if d & PERFORMANCE != 0 {
            self.performance.save();
        }
        if d & RULES != 0 {
            let _ = velvet_core::save(RULES_FILE, &self.rules);
        }
        kit::tell(json!({ "do": "settings" }));
    }
}
