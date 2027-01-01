//! Settings, in sections.
use crate::kit::{self, DISPLAY, Look, Rows, photo};
use crate::store::{PERFORMANCE, RULES, SETTINGS};
use crate::{App, TOP};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use velvet_core::library::Wallpaper;
use velvet_core::settings::{AppRule, arrange, rule, scaler};
use velvet_gfx::controls::{Kind, Scroll, TextField};
use velvet_gfx::window::post;
use velvet_gfx::{Align, Color, Font, Rect, Ui, VAlign, rect, ui};
use velvet_shell::saver::{Words, lock_words};
use velvet_shell::sys::{self, files};
use velvet_shell::updates::{self, Update};
use velvet_shell::wins;

const PAGES: [(&str, &str); 7] = [
    ("\u{E713}", "General"),
    ("\u{E91B}", "Fondos"),
    ("\u{E769}", "Pausas"),
    ("\u{E7F4}", "Salvapantallas"),
    ("\u{E72E}", "Pantalla de bloqueo"),
    ("\u{E896}", "Actualizaciones"),
    ("\u{E946}", "Acerca de"),
];

#[derive(Default, Clone, Debug)]
pub enum News {
    #[default]
    Unknown,
    Asking,
    Last,
    New(Update),
    Getting(Update, f32),
    Failed(String),
}

#[derive(Default)]
pub struct Settings {
    at: usize,
    scroll: Scroll,
    palette: Option<&'static str>,
    pub state: News,
    quote: Option<(TextField, TextField)>,
    moving: bool,
}

impl Settings {
    pub fn select(&mut self, name: &str) {
        self.at = PAGES.iter().position(|p| p.1 == name).unwrap_or(0);
        self.scroll = Scroll::default();
    }

    /// The version waiting to be installed.
    pub fn news(&self) -> Option<String> {
        match &self.state {
            News::New(u) | News::Getting(u, _) => Some(u.version.clone()),
            _ => None,
        }
    }
}

/// Asks whether there is something newer.
pub fn look_for_news(app: &mut App, quiet: bool) {
    if matches!(app.settings.state, News::Asking | News::Getting(..)) {
        return;
    }
    app.settings.state = News::Asking;
    let beta = app.store.settings.beta;
    sys::spawn(move || {
        let r = updates::check(beta);
        post(move || {
            kit::later(move |app| {
                app.settings.state = match r {
                    Ok(Some(u)) => News::New(u),
                    Ok(None) => News::Last,
                    Err(_) if quiet => News::Unknown,
                    Err(e) => News::Failed(e),
                }
            })
        });
    });
}

fn get_news(app: &mut App, u: Update) {
    app.settings.state = News::Getting(u.clone(), 0.0);
    sys::spawn(move || {
        let mut last = 0.0;
        let r = updates::download(&u, |k| {
            if k - last > 0.01 {
                last = k;
                post(move || {
                    kit::later(move |app| {
                        if let News::Getting(_, p) = &mut app.settings.state {
                            *p = k;
                        }
                    })
                });
            }
            true
        })
        .and_then(|f| updates::install(&f));
        post(move || {
            kit::later(move |app| {
                app.settings.state = match r {
                    Ok(()) => News::Getting(u, 1.0),
                    Err(e) => News::Failed(e),
                }
            })
        });
    });
}

pub fn paint(app: &mut App, ui: &mut Ui, r: Rect, look: &Look) {
    let ink = look.ink;
    let left = rect(r.x, TOP, 226.0, r.h - TOP);
    for (i, (g, name)) in PAGES.into_iter().enumerate() {
        let b = rect(left.x + 2.0, left.y + i as f32 * 44.0, left.w - 14.0, 42.0);
        let (a, h, _) = ui.pressable(ui::id(("section", i)), b);
        let on = ui.on(ui::id(("section on", i)), app.settings.at == i);
        ui.c.fill(b, 11.0, ink.text.fade(0.05 * h.max(on) + 0.05 * on));
        ui.c.icon(g, rect(b.x + 12.0, b.y, 20.0, b.h), 15.0, ink.text.fade(0.75).mix(ink.accent, on));
        ui.c.text(name, rect(b.x + 42.0, b.y, b.w - 50.0, b.h), &Font::ui(13.5).weight(if on > 0.5 { 600 } else { 480 }), ink.text.fade(0.82 + 0.18 * on), Align::Left, VAlign::Middle);
        if a.clicked {
            app.settings.at = i;
            app.settings.scroll = Scroll::default();
            app.settings.quote = None;
        }
    }
    let name = PAGES[app.settings.at].1;
    let view = rect(left.right() + 6.0, 0.0, r.right() - left.right() - 12.0, r.h);
    let id = ui::id(("settings", name));
    let off = ui.scrolled(id, &app.settings.scroll);
    // Lines that are too long are hard to follow.
    let (x, w) = (view.x + 10.0, (view.w - 36.0).min(760.0));
    ui.clip(view);
    let y = TOP - off;
    ui.c.text(name, rect(x, y, w, 36.0), &Font::new(DISPLAY, 26.0, 680), ink.text, Align::Left, VAlign::Middle);
    let wheel = std::mem::take(&mut ui.wheel);
    let place = rect(x, y + 52.0, w, 0.0);
    let end = match name {
        "General" => general(app, ui, place, look),
        "Fondos" => walls(app, ui, place, look),
        "Pausas" => pauses(app, ui, place, look),
        "Salvapantallas" => saver(app, ui, place, look),
        "Pantalla de bloqueo" => lock(app, ui, place, look),
        "Actualizaciones" => news(app, ui, place, look),
        _ => about(app, ui, place, look),
    };
    ui.wheel = wheel;
    ui.unclip();
    let mut s = app.settings.scroll;
    ui.scroll(id, kit::under_title(view), end + off + 30.0 - TOP, &mut s, ink);
    app.settings.scroll = s;
}

/// Turns one of them over and keeps it.
macro_rules! flip {
    ($app:expr, $rows:expr, $field:ident, $name:expr, $about:expr) => {
        if $rows.switch($name, $about, $app.store.settings.$field) {
            $app.store.settings.$field = !$app.store.settings.$field;
            $app.store.touch(SETTINGS);
            true
        } else {
            false
        }
    };
}

pub fn set_startup(on: bool, alone: bool) {
    if !alone {
        let exe = std::env::current_exe().unwrap_or_default().with_file_name("velvet.exe");
        velvet_shell::startup::set(on.then_some(exe.as_path()));
    }
}

fn general(app: &mut App, ui: &mut Ui, r: Rect, look: &Look) -> f32 {
    let mut rows = Rows::new(ui, *look, r);
    if let Some(i) = rows.choice("Colores de esta ventana", "", &["Como Windows", "Claros", "Oscuros"], app.store.settings.theme.clamp(0, 2) as usize) {
        app.store.settings.theme = i as i32;
        app.store.touch(SETTINGS);
    }
    if flip!(app, rows, startup, "Abrir con Windows", "Tu escritorio estará listo al encender el PC") {
        set_startup(app.store.settings.startup, app.alone);
    }
    flip!(app, rows, tray_icon, "Icono junto al reloj", "Desde él se cambia el fondo, se pausa y se sale");
    if rows.switch("Modo optimizado", "Los fondos quedan quietos y las ventanas de Velvet no se mueven más de lo justo. Para jugar o para equipos modestos", app.store.performance.optimized) {
        app.store.performance.optimized = !app.store.performance.optimized;
        app.store.touch(PERFORMANCE);
    }
    if rows.button("Bienvenida", "La introducción, con su configuración paso a paso", "Ver otra vez") {
        app.go("welcome");
    }
    if rows.button("Salir de Velvet", "Vuelven la barra y el fondo de Windows", "Salir") {
        app.store.flush();
        kit::ask(json!({ "do": "quit" }), |_| {
            velvet_gfx::window::timer(400, false, velvet_gfx::window::quit);
        });
    }
    rows.y
}

fn walls(app: &mut App, ui: &mut Ui, r: Rect, look: &Look) -> f32 {
    let mut rows = Rows::new(ui, *look, r);
    let ways = [(scaler::UNIFORM_FILL, "Llenar"), (scaler::UNIFORM, "Entero"), (scaler::FILL, "Estirar"), (scaler::NONE, "Tamaño real")];
    let s = &app.store.settings;
    let at = ways.iter().position(|w| w.0 == s.scaling).unwrap_or(0);
    if let Some(i) = rows.choice("Encaje en la pantalla", "", &ways.map(|w| w.1), at) {
        app.store.settings.scaling = ways[i].0;
        app.store.touch(SETTINGS);
    }
    if app.store.screens.len() > 1 {
        let at = app.store.settings.arrangement.clamp(0, 2) as usize;
        if let Some(i) = rows.choice("Con varias pantallas", "", &["Uno en cada una", "Uno a lo largo de todas", "El mismo en todas"], at) {
            app.store.settings.arrangement = i as i32;
            app.store.touch(SETTINGS);
        }
    }
    let reacts = app.store.settings.input_forward != 0;
    if rows.switch("Reaccionan al ratón", "Los fondos animados siguen al puntero", reacts) {
        app.store.settings.input_forward = !reacts as i32;
        app.store.touch(SETTINGS);
    }
    flip!(app, rows, desktop_auto, "Dejar la imagen también en Windows", "Al cerrar Velvet queda una foto de tu fondo en lugar del anterior");
    rows.title("Sonido");
    if let Some(v) = rows.number("Volumen de los vídeos", "", app.store.settings.volume, (0, 100), " %") {
        app.store.settings.volume = v;
        app.store.touch(SETTINGS);
    }
    flip!(app, rows, audio_only_desktop, "Solo con el escritorio a la vista", "Se callan al usar otra ventana");
    if app.store.screens.len() > 1 && let Some(i) = rows.choice("Suenan", "", &["Solo la pantalla principal", "Todas"], (app.store.settings.audio_displays == 1) as usize) {
        app.store.settings.audio_displays = i as i32;
        app.store.touch(SETTINGS);
    }
    rows.title("Biblioteca");
    let dir = app.store.settings.library();
    let label = if app.settings.moving { "Copiando…" } else { "Cambiar" };
    if rows.button("Carpeta de tus fondos", &dir.to_string_lossy(), label) && !app.settings.moving {
        let from = dir.clone();
        files::pick(files::What::Folder, false, move |v| {
            if let Some(to) = v.into_iter().next() {
                kit::later(move |app| move_library(app, from, to));
            }
        });
    }
    if rows.button("Abrir la carpeta", "", "Abrir") {
        velvet_shell::open(&dir.to_string_lossy());
    }
    rows.y
}

/// Copies everything first; only when all of it is there the new folder is used. The old one is left as it was.
fn move_library(app: &mut App, from: PathBuf, to: PathBuf) {
    if to.starts_with(&from) || from.starts_with(&to) {
        return app.say("Elige una carpeta que no esté dentro de la actual");
    }
    let to = to.join("Velvet Desktop");
    app.settings.moving = true;
    sys::spawn(move || {
        let r = copy_all(&from, &to).map_err(|e| e.to_string());
        post(move || {
            kit::later(move |app| {
                app.settings.moving = false;
                if let Err(e) = r {
                    return app.say(format!("No se pudo copiar: {e}"));
                }
                app.store.settings.wallpaper_dir = Some(to.to_string_lossy().into_owned());
                app.store.touch(SETTINGS);
                app.store.flush();
                for s in app.store.screens.clone() {
                    if let Ok(rest) = Path::new(&s.wallpaper).strip_prefix(&from) {
                        let key = to.join(rest).to_string_lossy().into_owned();
                        velvet_core::adjust::Adjust::save(&key, velvet_core::adjust::Adjust::of(&s.wallpaper));
                        app.store.show(&key, &s.title, Some(s.id));
                    }
                }
                app.library.refresh(&app.store);
                app.offer("Tus fondos están en la carpeta nueva", Some(("Ver la antigua".into(), Box::new(move |_: &mut App| velvet_shell::open(&from.to_string_lossy())))));
            })
        });
    });
}

fn copy_all(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let t = to.join(e.file_name());
        if e.file_type()?.is_dir() {
            copy_all(&e.path(), &t)?;
        } else {
            std::fs::copy(e.path(), t)?;
        }
    }
    Ok(())
}

fn pauses(app: &mut App, ui: &mut Ui, r: Rect, look: &Look) -> f32 {
    let mut rows = Rows::new(ui, *look, r);
    macro_rules! rest {
        ($field:ident, $name:expr, $about:expr) => {{
            let on = app.store.settings.$field == rule::PAUSE;
            if rows.switch($name, $about, on) {
                app.store.settings.$field = if on { rule::IGNORE } else { rule::PAUSE };
                app.store.touch(SETTINGS);
            }
        }};
    }
    rows.text("Un fondo en pausa se queda quieto y deja de gastar. Se pausa solo cuando:");
    rest!(fullscreen_pause, "Una ventana lo tapa entero", "Maximizada o a pantalla completa");
    if app.store.settings.fullscreen_pause == rule::PAUSE {
        rest!(focus_pause, "Estás usando cualquier ventana", "Aunque se siga viendo el fondo a los lados");
        let ways = ["La que estás usando", "Todas las abiertas", "Solo los juegos", "Lo que queda a la vista"];
        let at = app.store.settings.pause_algorithm.clamp(0, 3) as usize;
        if let Some(i) = rows.choice("Qué ventanas cuentan", "", &ways, at) {
            app.store.settings.pause_algorithm = i as i32;
            app.store.touch(SETTINGS);
        }
        if app.store.screens.len() > 1 && let Some(i) = rows.choice("Se pausan", "", &["Solo esa pantalla", "Todas"], (app.store.settings.pause_scope == 1) as usize) {
            app.store.settings.pause_scope = i as i32;
            app.store.touch(SETTINGS);
        }
    }
    rest!(battery_pause, "El PC va con batería", "");
    rest!(saver_pause, "El ahorro de energía está activo", "");
    rest!(remote_pause, "Te conectas a distancia", "Escritorio remoto");
    rows.title("Programas");
    rows.text("Con estos abiertos a la vista, el fondo siempre descansa.");
    let mut gone = None;
    for (i, a) in app.store.rules.iter().enumerate().filter(|r| r.1.rule == rule::PAUSE) {
        let b = rows.row(&a.app_name, "", 30.0);
        if rows.ui.icon_button(ui::id(("rule", i)), b, "\u{E711}", 11.0, look.ink).clicked {
            gone = Some(i);
        }
    }
    if let Some(i) = gone {
        app.store.rules.remove(i);
        app.store.touch(RULES);
    }
    let b = rows.row("Añadir uno", "De los que tienes abiertos ahora, o buscando su archivo", 104.0);
    if rows.ui.button(ui::id("add rule"), b, "Elegir", "\u{E710}", Kind::Plain, look.ink) {
        choose_program(b, look);
    }
    rows.y
}

fn choose_program(at: Rect, look: &Look) {
    use velvet_shell::popup::Entry;
    let mut names: Vec<String> = wins::visible().into_iter().filter_map(wins::exe_of).filter_map(|p| Some(p.file_stem()?.to_string_lossy().into_owned())).filter(|n| !n.to_lowercase().starts_with("velvet")).collect();
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup();
    let add = |n: String| kit::later(move |app| {
        if !app.store.rules.iter().any(|r| r.app_name.eq_ignore_ascii_case(&n)) {
            app.store.rules.push(AppRule { app_name: n, rule: rule::PAUSE });
            app.store.touch(RULES);
        }
    });
    let mut v: Vec<Entry> = names.into_iter().take(12).map(|n| Entry::item("\u{E7C4}", n.clone(), move || add(n.clone()))).collect();
    if !v.is_empty() {
        v.push(Entry::Line);
    }
    v.push(Entry::item("\u{E721}", "Buscar su archivo…", move || {
        files::pick(files::What::Programs, false, move |v| {
            if let Some(n) = v.first().and_then(|p| p.file_stem()).map(|n| n.to_string_lossy().into_owned()) {
                add(n);
            }
        });
    }));
    kit::menu(at, look, v);
}

/// Every wallpaper, small. Returns the one chosen and the height used.
pub fn grid(app: &mut App, ui: &mut Ui, r: Rect, least: f32, now: &str, look: &Look, filter: impl Fn(&Wallpaper) -> bool) -> (Option<Wallpaper>, f32) {
    let list: Vec<Wallpaper> = app.library.list.iter().filter(|w| filter(w)).cloned().collect();
    let gap = 10.0;
    let cols = ((r.w + gap) / (least + gap)).floor().max(2.0);
    let w = (r.w - gap * (cols - 1.0)) / cols;
    let h = (w * 0.6).round();
    let mut out = None;
    for (i, p) in list.iter().enumerate() {
        let b = rect(r.x + (i as f32 % cols) * (w + gap), r.y + (i as f32 / cols).floor() * (h + gap), w, h);
        if b.bottom() < 0.0 || b.y > ui.c.h {
            continue;
        }
        let key = p.key();
        let (a, over, q) = ui.pressable(ui::id(("small", &key)), b);
        let img = app.library.thumb(ui, p);
        photo(ui, img.as_ref(), q, 9.0, "\u{E91B}", look.ink);
        let on = ui.on(ui::id(("small on", &key)), key == now);
        ui.c.stroke(q.inset(-3.0), 12.0, 2.0, look.ink.accent.a(on));
        ui.c.stroke(q, 9.0, 1.0, look.ink.text.fade(0.08 + 0.25 * over));
        if a.clicked {
            out = Some(p.clone());
        }
    }
    (out, (list.len() as f32 / cols).ceil() * (h + gap))
}

/// The wallpaper kept only for the screensaver. Same file as 1.x: a list for each way of placing them.
fn saver_wallpaper() -> String {
    let v: Vec<Value> = velvet_core::load(velvet_core::layout::SCREENSAVER);
    let of = |l: i64| v.iter().find(|s| s["Layout"] == l).and_then(|s| s["Wallpapers"][0]["LivelyInfoPath"].as_str());
    of(arrange::DUPLICATE as i64).unwrap_or("").into()
}

fn set_saver_wallpaper(app: &mut App, key: &str) {
    let mut v: Vec<Value> = velvet_core::load(velvet_core::layout::SCREENSAVER);
    v.retain(|s| s["Layout"] != arrange::DUPLICATE);
    let screen = velvet_core::layout::load().into_iter().find(|e| e.screen.is_primary).map(|e| e.screen).unwrap_or_default();
    v.push(json!({ "Layout": arrange::DUPLICATE, "Wallpapers": [velvet_core::layout::Entry { screen, wallpaper: key.into() }] }));
    let _ = velvet_core::save(velvet_core::layout::SCREENSAVER, &v);
    app.store.settings.screensaver_arrangement = arrange::DUPLICATE;
    app.store.touch(SETTINGS);
}

fn saver(app: &mut App, ui: &mut Ui, r: Rect, look: &Look) -> f32 {
    let mut rows = Rows::new(ui, *look, r);
    let times = [0, 1, 2, 3, 5, 10, 15, 30, 60];
    let names = ["Nunca", "1 minuto", "2 minutos", "3 minutos", "5 minutos", "10 minutos", "15 minutos", "30 minutos", "1 hora"];
    let idle = app.store.settings.screensaver_idle;
    let at = times.iter().position(|t| *t >= idle).unwrap_or(times.len() - 1);
    if let Some(i) = rows.choice("Aparece tras", "Sin tocar el ratón ni el teclado", &names, at) {
        app.store.settings.screensaver_idle = times[i];
        app.store.touch(SETTINGS);
    }
    if rows.button("Verlo ahora", "Se va al mover el ratón", "Probar") {
        app.store.flush();
        kit::tell(json!({ "do": "screensaver" }));
    }
    flip!(app, rows, screensaver_fade, "Avisar oscureciendo", "La pantalla se apaga poco a poco antes de empezar");
    flip!(app, rows, screensaver_audio_check, "Esperar mientras suena música", "Con un vídeo a pantalla completa nunca aparece");
    if let Some(v) = rows.number("Volumen del fondo", "", app.store.settings.screensaver_volume, (0, 100), " %") {
        app.store.settings.screensaver_volume = v;
        app.store.touch(SETTINGS);
    }
    flip!(app, rows, screensaver_lock, "Pedir la contraseña al volver", "Bloquea la sesión");
    if app.store.settings.screensaver_lock && let Some(v) = rows.number("Margen antes de bloquear", "Si vuelves antes, no la pide", app.store.settings.screensaver_grace, (0, 60), " s") {
        app.store.settings.screensaver_grace = v;
        app.store.touch(SETTINGS);
    }
    let own = app.store.settings.screensaver_type == 1;
    if let Some(i) = rows.choice("Qué se ve", "", &["El fondo del escritorio", "Otro fondo"], own as usize) {
        app.store.settings.screensaver_type = i as i32;
        app.store.touch(SETTINGS);
    }
    let y = rows.y;
    if !own {
        return y;
    }
    let now = saver_wallpaper();
    let (pick, used) = grid(app, ui, rect(r.x, y + 12.0, r.w, 0.0), 130.0, &now, look, |w| !w.kind.is_program());
    if let Some(w) = pick {
        set_saver_wallpaper(app, &w.key());
    }
    y + 12.0 + used
}

fn lock(app: &mut App, ui: &mut Ui, r: Rect, look: &Look) -> f32 {
    let ink = look.ink;
    let s = app.store.settings.clone();
    let words = Words::of(&s);
    let h = (r.w * 0.42).round();
    let p = rect(r.x, r.y, (h * 16.0 / 9.0).round(), h);
    ui.c.shadow(p, 16.0, 26.0, 10.0, Color::BLACK.a(0.25));
    photo(ui, app.wall.still.as_ref(), p, 16.0, "\u{E72E}", ink);
    ui.c.layer_round(p, 16.0, 1.0);
    match s.lock_screen_blend {
        1 => app.wall.paint_soft(ui, p),
        2 => ui.c.fill(p, 0.0, Color::BLACK.a(0.30)),
        _ => {}
    }
    lock_words(&ui.c, p, s.lock_screen_blend, &words);
    // Windows writes the time over it.
    let c = velvet_shell::world::clock();
    ui.c.text(&format!("{}:{:02}", c.hour, c.minute), rect(p.x, p.y + p.h * 0.12, p.w, p.h * 0.2), &Font::new(DISPLAY, p.h * 0.17, 600), Color::WHITE, Align::Center, VAlign::Middle);
    ui.c.text(&format!("{}, {} de {}", c.weekday_name(), c.day, c.month_name()), rect(p.x, p.y + p.h * 0.32, p.w, p.h * 0.08), &Font::ui(p.h * 0.046), Color::WHITE.a(0.9), Align::Center, VAlign::Middle);
    ui.c.unlayer();

    let mut rows = Rows::new(ui, *look, rect(r.x, p.bottom() + 24.0, r.w, 0.0));
    flip!(app, rows, lock_screen_auto, "Poner tu fondo en la pantalla de bloqueo", "Una foto de él, que cambia cuando cambias de fondo");
    if let Some(i) = rows.choice("Acabado", "", &["Tal cual", "Desenfocado", "Oscuro", "Viñeta"], s.lock_screen_blend.clamp(0, 3) as usize) {
        app.store.settings.lock_screen_blend = i as i32;
        app.store.touch(SETTINGS);
    }
    rows.title("Frase");
    let mut new = words.clone();
    if rows.switch("Escribir una frase encima", "", words.quote_enabled) {
        new.quote_enabled = !words.quote_enabled;
    }
    if new.quote_enabled {
        let (q, a) = app.settings.quote.get_or_insert_with(|| (TextField::new(&words.quote_text), TextField::new(&words.quote_author)));
        for (i, (f, hint, about)) in [(q, "La frase", "Frase"), (a, "Quién la dijo", "Autor")].into_iter().enumerate() {
            let b = rows.row(about, "", r.w * 0.66);
            rows.ui.c.fill(b, 9.0, ink.fill());
            if rows.ui.field(ui::id(("quote", i)), b.pad(12.0, 0.0), f, hint, &Font::ui(13.5), ink).changed {
                if i == 0 { new.quote_text = f.text.clone() } else { new.quote_author = f.text.clone() }
            }
        }
        let list = ["Arriba, izquierda", "Arriba, centro", "Arriba, derecha", "En el centro", "Abajo, izquierda", "Abajo, centro", "Abajo, derecha"];
        if let Some(i) = rows.choice("Sitio", "", &list, words.quote_position.min(6)) {
            new.quote_position = i;
        }
        let mut open = app.settings.palette;
        if let Some(c) = rows.colors("Color del autor", "", &words.accent_color_hex, Color::hex(0x38BDF8), &mut open) {
            new.accent_color_hex = if c.is_empty() { "#38BDF8".into() } else { c };
        }
        app.settings.palette = open;
    }
    let y = rows.y;
    let same = (new.quote_enabled, &new.quote_text, &new.quote_author, new.quote_position, &new.accent_color_hex) == (words.quote_enabled, &words.quote_text, &words.quote_author, words.quote_position, &words.accent_color_hex);
    if !same {
        // The rest of what 1.x kept there stays.
        let mut v: Value = s.lock_screen_widgets.as_deref().and_then(|j| serde_json::from_str(j).ok()).unwrap_or(json!({}));
        for (k, x) in [("QuoteEnabled", json!(new.quote_enabled)), ("QuoteText", json!(new.quote_text)), ("QuoteAuthor", json!(new.quote_author)), ("QuotePosition", json!(new.quote_position)), ("AccentColorHex", json!(new.accent_color_hex))] {
            v[k] = x;
        }
        app.store.settings.lock_screen_widgets = Some(v.to_string());
        app.store.touch(SETTINGS);
    }
    y
}

fn news(app: &mut App, ui: &mut Ui, r: Rect, look: &Look) -> f32 {
    let ink = look.ink;
    let (title, text) = match &app.settings.state {
        News::Unknown => (concat!("Tienes la versión ", env!("CARGO_PKG_VERSION")).into(), "Velvet mira una vez al día si hay algo más nuevo.".to_owned()),
        News::Asking => ("Buscando…".into(), "Preguntando a GitHub por la última versión publicada.".into()),
        News::Last => ("Tienes la última versión".into(), concat!("La ", env!("CARGO_PKG_VERSION"), ". No hay nada más nuevo publicado.").into()),
        News::New(u) => (format!("Hay una versión nueva: {}", u.version), format!("Ocupa {:.0} MB. Se instala sola y vuelve a abrir Velvet con todo como lo tienes.", u.size as f64 / 1e6)),
        News::Getting(u, k) if *k >= 1.0 => (format!("Instalando la {}", u.version), "Velvet se cerrará un momento.".into()),
        News::Getting(u, k) => (format!("Descargando la {}", u.version), format!("{:.0} de {:.0} MB", *k as f64 * u.size as f64 / 1e6, u.size as f64 / 1e6)),
        News::Failed(e) => ("No se pudo comprobar".into(), e.clone()),
    };
    let b = rect(r.x, r.y, r.w, 108.0);
    ui.c.fill(b, 16.0, ink.text.fade(0.055));
    ui.c.text(&title, rect(b.x + 24.0, b.y + 20.0, b.w - 230.0, 30.0), &Font::new(DISPLAY, 19.0, 650), ink.text, Align::Left, VAlign::Middle);
    ui.c.text(&text, rect(b.x + 24.0, b.y + 52.0, b.w - 230.0, 40.0), &Font::ui(13.0).wrap().lead(1.35), ink.soft(), Align::Left, VAlign::Top);
    let q = rect(b.right() - 184.0, b.cy() - 18.0, 162.0, 36.0);
    match app.settings.state.clone() {
        News::New(u) => {
            if ui.button(ui::id("get"), q, "Instalar", "\u{E896}", Kind::Primary, ink) {
                get_news(app, u);
            }
        }
        News::Getting(_, k) => {
            let k = ui.spring(ui::id("got"), k, 0.3, 1.0);
            ui.c.fill(rect(q.x, q.cy() - 3.0, q.w, 6.0), 3.0, ink.fill());
            ui.c.fill(rect(q.x, q.cy() - 3.0, q.w * k, 6.0), 3.0, ink.accent);
        }
        News::Asking => {}
        _ => {
            if ui.button(ui::id("ask"), q, "Buscar ahora", "\u{E72C}", Kind::Primary, ink) {
                look_for_news(app, false);
            }
        }
    }
    let mut y = b.bottom() + 22.0;
    if let News::New(u) | News::Getting(u, _) = app.settings.state.clone() {
        ui.c.text("Novedades", rect(r.x, y, r.w, 26.0), &Font::new(DISPLAY, 17.0, 650), ink.text, Align::Left, VAlign::Middle);
        y += 34.0;
        for l in u.notes.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).take(60) {
            let head = l.starts_with('#');
            let item = l.starts_with("- ") || l.starts_with("* ");
            let t = l.trim_start_matches(['#', '-', '*', ' ']).replace("**", "").replace('`', "");
            let f = if head { Font::ui(14.0).weight(620).wrap() } else { Font::ui(13.5).wrap().lead(1.4) };
            let x = if item { 18.0 } else { 0.0 };
            let h = ui.c.measure(&t, &f, r.w - x).1;
            if item {
                ui.c.fill(rect(r.x + 2.0, y + 9.0, 8.0, 1.5), 0.0, ink.accent);
            }
            ui.c.text(&t, rect(r.x + x, y, r.w - x, h + 4.0), &f, if head { ink.text } else { ink.soft() }, Align::Left, VAlign::Top);
            y += h + if head { 10.0 } else { 7.0 };
        }
        y += 14.0;
    }
    let mut rows = Rows::new(ui, *look, rect(r.x, y, r.w, 0.0));
    if flip!(app, rows, beta, "Versiones de prueba", "Llegan antes, con más cosas por pulir") {
        app.settings.state = News::Unknown;
    }
    rows.text("Las versiones salen de la página del proyecto en GitHub. Antes de instalar se comprueba que el archivo es exactamente el publicado.");
    rows.y
}

fn about(app: &mut App, ui: &mut Ui, r: Rect, look: &Look) -> f32 {
    let ink = look.ink;
    if let Some(l) = &app.logo {
        ui.c.image(l, rect(r.x, r.y, 84.0, 84.0), 1.0);
    }
    ui.c.text("Velvet Desktop", rect(r.x + 104.0, r.y + 6.0, 400.0, 34.0), &Font::new(DISPLAY, 24.0, 680), ink.text, Align::Left, VAlign::Middle);
    ui.c.text(&format!("Versión {}, de {}", velvet_core::VERSION, velvet_core::COMPANY), rect(r.x + 104.0, r.y + 42.0, 500.0, 24.0), &Font::ui(13.5), ink.soft(), Align::Left, VAlign::Middle);
    let mut rows = Rows::new(ui, *look, rect(r.x, r.y + 110.0, r.w, 0.0));
    rows.text("© 2026 Quark Cloud Studios. Todos los derechos reservados. Puedes usarlo gratis, leer su código y hacer tus propios forks, pero no venderlos. Su cristal usa la óptica de liquid-rust, de al1h3n, con licencia MIT.");
    let home = format!("https://github.com/{}", velvet_core::REPO);
    if rows.button("Página del proyecto", &home, "Abrir") {
        velvet_shell::open(&home);
    }
    if rows.button("Contar un problema", "Se abre en GitHub, con tu propia cuenta", "Escribir") {
        velvet_shell::open(&format!("{home}/issues/new"));
    }
    if rows.button("Tus datos", "Ajustes, widgets y biblioteca. Nada de esto sale de tu PC", "Abrir carpeta") {
        velvet_shell::open(&velvet_core::data_dir().to_string_lossy());
    }
    if rows.button("Registro", "Lo que anota Velvet cuando algo falla", "Ver") {
        velvet_shell::open(&velvet_core::data_dir().join("velvet.log").to_string_lossy());
    }
    rows.y
}
