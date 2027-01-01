//! The right click on an empty place of the desktop, and the icons that hide with a double click.
use super::winmenu::{self, Do, Node};
use super::*;
use crate::looks;
use crate::popup::{Cards, Entry, Menu};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::mpsc::Sender;
use velvet_art::{Data, scenes, widgets as art};
use velvet_core::island::Island;
use velvet_core::library;
use velvet_core::settings::Settings;
use velvet_gfx::{Color, Image, ui};
use serde_json::json;
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::UI::Shell::FOLDERID_Desktop;
use windows_core::w;

static HIDDEN: AtomicBool = AtomicBool::new(false);

fn icon_list() -> Option<HWND> {
    wins::all().into_iter().find_map(|h| unsafe {
        let v = FindWindowExW(Some(h), None, w!("SHELLDLL_DefView"), None).ok()?;
        FindWindowExW(Some(v), None, w!("SysListView32"), None).ok()
    })
}

/// Whether there is an icon there. Asks Explorer, so never from the hook.
fn on_icon(p: POINT) -> bool {
    crate::fx::icons().iter().any(|r| r.contains(p.x as f32, p.y as f32))
}

pub fn right_click(p: POINT) {
    if on_icon(p) {
        return replay_right();
    }
    post(move || {
        let Some(m) = cfg(mods::DESKMENU) else { return };
        let Some(mon) = crate::skin::monitor_at(p.x as f32, p.y as f32) else { return };
        // Its corner where the click was.
        let place = Place { anchor: rect(p.x as f32 + WIDE * mon.scale / 2.0, p.y as f32, 1.0, 1.0), edge: 1, gap: 2.0 };
        popup::show_menu(place, Skin::of_panel(&m), menu(mon.work.h / mon.scale - 16.0));
    });
}

pub fn double_click(p: POINT) {
    if !on_icon(p) {
        post(toggle_icons);
    }
}

pub fn toggle_icons() {
    let Some(h) = icon_list() else { return };
    let hide = unsafe { IsWindowVisible(h) }.as_bool();
    HIDDEN.store(hide, Relaxed);
    unsafe {
        let _ = ShowWindowAsync(h, if hide { SW_HIDE } else { SW_SHOWNA });
    }
}

pub fn icons_back() {
    if HIDDEN.swap(false, Relaxed) {
        show_icons();
    }
}

/// Unless the person hid them with Windows' own menu.
pub fn show_icons() {
    const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
    if crate::sys::user::reg_number(HKEY_CURRENT_USER, KEY, "HideIcons") != Some(1) && let Some(h) = icon_list() {
        unsafe {
            let _ = ShowWindowAsync(h, SW_SHOWNA);
        }
    }
}

const WIDE: f32 = 324.0;

pub fn menu(most: f32) -> Menu {
    Menu::new(entries()).sized(WIDE, most)
}

pub fn entries() -> Vec<Entry> {
    use crate::{open, open_app};
    let paused = crate::rules::is_paused();
    // What was drawn over another wallpaper is drawn again.
    let wall = crate::walls::get().and_then(|w| w.current().first().map(|c| c.1.clone())).unwrap_or_default();
    if OVER.with(|o| o.replace(wall.clone())) != wall {
        MADE.with(|m| m.borrow_mut().retain(|k, _| k.starts_with("scene:") || k.starts_with("theme look|")));
    }
    let (walls, themes, widgets) = (Rc::new(walls()), Rc::new(themes()), Rc::new(widgets()));
    let system = Rc::new(System::new());
    vec![
        Entry::item("\u{E893}", "Otro fondo", crate::next_wallpaper),
        Entry::item(if paused { "\u{E768}" } else { "\u{E769}" }, if paused { "Reanudar el fondo" } else { "Pausar el fondo" }, || {
            crate::rules::toggle();
        }),
        Entry::fold("\u{E7B5}", "Elegir fondo", move || vec![Entry::Cards(walls.clone())]),
        Entry::fold("\u{E790}", "Temas", move || {
            let mut v = vec![Entry::Cards(themes.clone())];
            if velvet_core::data_dir().join(BEFORE).exists() {
                v.push(Entry::item("\u{E7A7}", "Volver a como estaba", back));
            }
            v
        }),
        Entry::fold("\u{E71D}", "Widgets", move || vec![Entry::Cards(widgets.clone())]),
        Entry::item("\u{E70F}", "Mods", || open_app("mods")),
        Entry::Line,
        Entry::item("\u{E8B7}", "Abrir la carpeta Escritorio", || {
            if let Some(d) = crate::sys::folder(&FOLDERID_Desktop) {
                open(&d.to_string_lossy());
            }
        }),
        Entry::item("\u{E7B3}", if HIDDEN.load(Relaxed) { "Mostrar los iconos" } else { "Ocultar los iconos" }, toggle_icons),
        Entry::Line,
        Entry::fold("\u{E712}", "Menú completo", move || system.entries()),
    ]
}

// ---------- What Windows offers ----------

/// Asked when the menu opens, so it is ready when it is unfolded.
struct System {
    list: Rc<RefCell<Option<Vec<Node>>>>,
    tell: Option<Sender<Do>>,
}

thread_local! {
    /// The list of the menu that is open: the worker's answer comes here.
    static ASKED: RefCell<Rc<RefCell<Option<Vec<Node>>>>> = Default::default();
}

impl System {
    fn new() -> System {
        let list = Rc::new(RefCell::new(None));
        if crate::desk::DETACHED.load(Relaxed) {
            *list.borrow_mut() = Some(sample_nodes());
            return System { list, tell: None };
        }
        ASKED.with(|a| *a.borrow_mut() = list.clone());
        let tell = winmenu::open(|l| {
            post(move || {
                ASKED.with(|a| *a.borrow().borrow_mut() = Some(l));
                popup::redraw("menu");
            })
        });
        System { list, tell: Some(tell) }
    }

    fn entries(&self) -> Vec<Entry> {
        match &*self.list.borrow() {
            None => vec![Entry::Note("Cargando…".into())],
            Some(l) => {
                let mut v = convert(&gather(l), &self.tell);
                // Windows does not always give its own.
                if !l.iter().any(|n| matches!(n, Node::Item { text, .. } if text.contains("Terminal"))) {
                    v.push(Entry::item("\u{E756}", "Abrir en Terminal", || {
                        if let Some(d) = crate::sys::folder(&FOLDERID_Desktop) {
                            crate::run("wt.exe", &format!("-d \"{}\"", d.display()));
                        }
                    }));
                }
                v
            }
        }
    }
}

/// What other programs add goes together in its own part, so the menu is not so long.
fn gather(list: &[Node]) -> Vec<Node> {
    let other = |n: &Node| matches!(n, Node::Item { text, verb, run: Do::Run(_), .. } if icon(verb).is_none() && !text.contains("Terminal"));
    let (others, mut all): (Vec<Node>, Vec<Node>) = list.iter().cloned().partition(other);
    if others.len() < 2 {
        return list.to_vec();
    }
    all.extend([Node::Line, Node::Group(OTHERS.into(), others)]);
    winmenu::neat(all)
}

const OTHERS: &str = "Otros programas";

#[test]
fn other_programs_go_together() {
    let item = |t: &str, v: &str| Node::Item { text: t.into(), verb: v.into(), on: false, run: Do::Run(1) };
    let (a, b, t, p) = (item("Git", "git"), item("Code", ""), item("Abrir en Terminal", "{9F}"), item("Personalizar", "Personalize"));
    let got = gather(&[a.clone(), b.clone(), Node::Line, t.clone(), p.clone()]);
    assert_eq!(got, vec![t, p, Node::Line, Node::Group(OTHERS.into(), vec![a.clone(), b])]);
    assert_eq!(gather(&[a.clone()]), vec![a]);
}

fn icon(verb: &str) -> Option<&'static str> {
    Some(match verb.to_lowercase().as_str() {
        "paste" => "\u{E77F}",
        "pastelink" | "newlink" => "\u{E71B}",
        "newfolder" => "\u{E8F4}",
        "display" => "\u{E7F4}",
        "personalize" => "\u{E771}",
        "undo" => "\u{E7A7}",
        "redo" => "\u{E7A6}",
        v if v.starts_with('.') => "\u{E8A5}",
        _ => return None,
    })
}

fn convert(list: &[Node], tell: &Option<Sender<Do>>) -> Vec<Entry> {
    list.iter()
        .map(|n| match n {
            Node::Line => Entry::Line,
            Node::Group(text, inside) => {
                let (inside, tell) = (inside.clone(), tell.clone());
                let glyph = match text.as_str() {
                    "Ver" => "\u{E8A9}",
                    "Ordenar por" => "\u{E8CB}",
                    OTHERS => "\u{E71D}",
                    _ => "\u{E710}",
                };
                Entry::fold(glyph, text.clone(), move || convert(&inside, &tell))
            }
            Node::Item { text, verb, on, run } => {
                let glyph = match run {
                    Do::Refresh => "\u{E72C}",
                    Do::Run(_) if text.contains("Terminal") => "\u{E756}",
                    Do::Run(_) => icon(verb).unwrap_or("\u{E8A7}"),
                    _ => "",
                };
                let (run, tell) = (run.clone(), tell.clone());
                let f = move || {
                    if let Some(t) = &tell {
                        let _ = t.send(run.clone());
                    }
                };
                Entry::Item { glyph, text: text.clone(), hint: String::new(), on: *on, run: Rc::new(f) }
            }
        })
        .collect()
}

fn sample_nodes() -> Vec<Node> {
    let item = |t: &str, v: &str| Node::Item { text: t.into(), verb: v.into(), on: false, run: Do::Run(1) };
    let refresh = Node::Item { text: "Actualizar".into(), verb: String::new(), on: false, run: Do::Refresh };
    vec![
        Node::Group("Ver".into(), winmenu::SIZES.iter().map(|s| item(s.0, "")).collect()),
        Node::Group("Ordenar por".into(), winmenu::SORTS.iter().map(|s| item(s.0, "")).collect()),
        refresh,
        Node::Line,
        Node::Group("Nuevo".into(), vec![item("Carpeta", "NewFolder"), item("Acceso directo", "NewLink"), item("Documento de texto", ".txt")]),
        Node::Line,
        item("Configuración de pantalla", "Display"),
        item("Personalizar", "Personalize"),
    ]
}

// ---------- The pictures ----------

thread_local! {
    /// The ones drawn here, kept while Velvet runs: they are small.
    static MADE: RefCell<HashMap<String, Image>> = Default::default();
    static DREW: Cell<f64> = const { Cell::new(-1.0) };
    static OVER: RefCell<String> = const { RefCell::new(String::new()) };
}

/// At most one is drawn in each frame, so the menu never stops.
fn made(ui: &mut Ui, key: &str, draw: impl FnOnce() -> Option<Image>) -> Option<Image> {
    if let Some(i) = MADE.with(|m| m.borrow().get(key).cloned()) {
        return Some(i);
    }
    ui.animate();
    if DREW.replace(ui.time) != ui.time && let Some(i) = draw() {
        MADE.with(|m| m.borrow_mut().insert(key.into(), i));
    }
    None
}

/// A scene as a still, already asked as `scene:…`.
fn scene(ui: &mut Ui, id: &str) -> Option<Image> {
    made(ui, &format!("scene:{id}"), || {
        let mut d = Data::sample();
        d.music.cover = None;
        scenes::Player::new(&crate::gpu(), scenes::find(id)?).ok()?.still(480, 270, &d).ok()
    })
}

fn walls() -> Cards {
    let mut all = library::scan(&Settings::load().library());
    all.retain(|w| scenes::from_old(&w.dir.file_name().unwrap_or_default().to_string_lossy()).is_none());
    let file = |w: &library::Wallpaper| if w.kind.is_program() { w.thumb.clone() } else { Some(w.file.clone()) };
    let files: HashMap<String, Vec<String>> = all.iter().map(|w| (w.key(), file(w).into_iter().chain(w.thumb.clone()).map(|p| p.to_string_lossy().into_owned()).collect())).collect();
    let mut list: Vec<(String, String)> = all.iter().map(|w| (w.key(), w.title.clone())).collect();
    list.extend(scenes::SCENES.iter().map(|s| (format!("scene:{}", s.id), s.title.to_string())));
    Cards {
        list,
        picture: Box::new(move |ui, key| match key.strip_prefix("scene:") {
            Some(id) => scene(ui, id),
            None => files.get(key)?.iter().find_map(|f| crate::apps::thumbnail(f, 480)),
        }),
        on: Box::new(|key| crate::walls::get().is_some_and(|w| w.current().first().is_some_and(|c| c.1 == key))),
        pick: Box::new(|key| {
            if let Some(w) = crate::walls::get() {
                w.set(key, None);
            }
        }),
    }
}

/// None, the full interfaces and the sets.
fn themes() -> Cards {
    let mut list = vec![("none".to_string(), "Sin tema".to_string())];
    for i in mods::CATALOG.iter().filter(|i| i.exclusive) {
        list.extend(i.themes.iter().map(|t| (format!("{}|{t}", i.id), if i.id == mods::GLASSOS { t.to_string() } else { format!("Velvet {t}") })));
    }
    list.extend(mods::LOOKS.iter().map(|l| (format!("look|{}", l.id), l.name.to_string())));
    let at = Rc::new(RefCell::new(crate::desktop::chosen(&mods::load()).map_or("none".to_string(), |m| format!("{}|{}", m.id, m.theme()))));
    let (is, kept) = (at.clone(), Cell::new(false));
    Cards {
        list,
        picture: Box::new(|ui, key| {
            let all = rect(0.0, 0.0, 800.0, 450.0);
            let look = key.strip_prefix("look|").and_then(|id| mods::LOOKS.iter().find(|l| l.id == id));
            let back = match look {
                Some(l) => scene(ui, l.scene)?,
                None => now(ui)?,
            };
            let key = key.to_string();
            made(ui, &format!("theme {key}"), move || {
                ui::snapshot(&crate::gpu(), all.w, all.h, 0.6, &back, 10, |ui| match (look, key.split_once('|')) {
                    (Some(l), _) => looks::look(ui, l, all),
                    (_, Some((id, theme))) => looks::desktop(ui, &Mod { id: id.into(), selected_theme: Some(theme.into()), ..Default::default() }, all),
                    _ => {}
                })
                .ok()
            })
        }),
        on: Box::new(move |key| *is.borrow() == key),
        pick: Box::new(move |key| {
            // What there was before trying themes in this menu.
            if !kept.replace(true) {
                keep();
            }
            put_theme(key);
            *at.borrow_mut() = key.into();
        }),
    }
}

/// The desktop as it was before the last themes.
const BEFORE: &str = "theme_before.json";

fn keep() {
    let wall = crate::walls::get().and_then(|w| w.current().first().map(|c| c.1.clone())).unwrap_or_default();
    let all = json!({ "mods": mods::load(), "island": Island::load(), "widgets": crate::widgets::all(), "wallpaper": wall });
    if let Err(e) = velvet_core::save(BEFORE, &all) {
        crate::log(&format!("tema de antes: {e}"));
    }
}

fn back() {
    let was: serde_json::Value = velvet_core::load(BEFORE);
    if let (Ok(all), Ok(i)) = (serde_json::from_value::<Vec<Mod>>(was["mods"].clone()), serde_json::from_value::<Island>(was["island"].clone())) {
        mods::save(&all);
        i.save();
        // Only if a set changed them: putting them again would lose the place of the keyboard in a note.
        if was["widgets"] != json!(crate::widgets::all()) {
            crate::order(json!({ "do": "widgets-set", "list": was["widgets"] }));
        }
        if let (Some(w), Some(k)) = (crate::walls::get(), was["wallpaper"].as_str().filter(|k| !k.is_empty())) {
            w.set(k, None);
        }
        crate::order(json!({ "do": "settings" }));
    }
    let _ = std::fs::remove_file(velvet_core::data_dir().join(BEFORE));
}

fn put_theme(key: &str) {
    let mut all = mods::load();
    if let Some(l) = key.strip_prefix("look|").and_then(|id| mods::LOOKS.iter().find(|l| l.id == id)) {
        looks::dress(&mut all, l);
        let mut i = Island::load();
        (i.enabled, i.theme) = (true, l.island.into());
        i.save();
        crate::order(json!({ "do": "widgets-set", "list": looks::widgets_of(l) }));
        if let Some(w) = crate::walls::get() {
            w.set(&format!("scene:{}", l.scene), None);
        }
    } else {
        let (id, theme) = key.split_once('|').unwrap_or_default();
        for m in all.iter_mut().filter(|m| mods::info_of(&m.id).is_some_and(|i| i.exclusive)) {
            m.is_enabled = m.id == id;
            if m.is_enabled {
                m.selected_theme = Some(theme.into());
            }
        }
    }
    mods::save(&all);
    crate::order(json!({ "do": "settings" }));
}

fn widgets() -> Cards {
    // Put from this menu: a second click takes them away. The ones that were there are never touched.
    let mine: Rc<RefCell<HashMap<String, u64>>> = Default::default();
    let ours = mine.clone();
    Cards {
        list: art::GROUPS.iter().flat_map(|g| art::DESIGNS.iter().filter(move |d| d.group == *g)).map(|d| (d.id.to_string(), d.name.to_string())).collect(),
        picture: Box::new(|ui, key| {
            let back = now(ui)?;
            made(ui, &format!("widget {key}"), || {
                let d = art::find(key)?;
                let (w, h) = (272.0, 154.0);
                let k = (w * 0.86 / d.size.0).min(h * 0.84 / d.size.1);
                ui::snapshot(&crate::gpu(), w, h, 1.5, &back, 6, |ui| {
                    ui.c.fill(rect(0.0, 0.0, w, h), 0.0, Color::BLACK.a(0.28));
                    looks::widget(ui, d, &art::sample(d, &Data::sample()), rect((w - d.size.0 * k) / 2.0, (h - d.size.1 * k) / 2.0, d.size.0 * k, d.size.1 * k), 0.2);
                })
                .ok()
            })
        }),
        on: Box::new(move |key| ours.borrow().contains_key(key) || crate::widgets::all().iter().any(|p| p.id == key)),
        pick: Box::new(move |key| {
            let was = mine.borrow_mut().remove(key);
            match was {
                Some(uid) => crate::widgets::remove(uid),
                None => {
                    if let Some(uid) = crate::widgets::add(key) {
                        mine.borrow_mut().insert(key.into(), uid);
                    }
                }
            }
        }),
    }
}

/// The wallpaper in use, small.
fn now(ui: &mut Ui) -> Option<Image> {
    if crate::desk::DETACHED.load(Relaxed) {
        return scene(ui, scenes::SCENES[0].id);
    }
    made(ui, "now", || {
        let w = crate::walls::get()?;
        let m = crate::monitors::all().into_iter().find(|m| m.primary)?;
        let img = Image::wrap(&crate::gpu(), w.picture_at(&m)?).ok()?;
        ui::snapshot(&crate::gpu(), 480.0, 270.0, 1.0, &img, 1, |_| {}).ok()
    })
}
