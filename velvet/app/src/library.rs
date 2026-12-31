//! Wallpapers: the one in use, large and alive, and the collection.
use crate::kit::{self, Look, nice, photo, tabs};
use crate::store::Store;
use crate::{App, Dialog, TOP};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Instant;
use velvet_art::{Data, scenes};
use velvet_core::adjust::Adjust;
use velvet_core::library::{self as lib, Kind as What, Wallpaper};
use velvet_gfx::canvas::Paint;
use velvet_gfx::controls::{Ink, Kind, Scroll, TextField};
use velvet_gfx::window::post;
use velvet_gfx::{Align, Color, Font, Image, Rect, Ui, VAlign, rect, ui};
use velvet_shell::popup::Entry;
use velvet_shell::sys::{self, files};
use velvet_shell::walls::Show;
use velvet_shell::apps;

const FILTERS: [&str; 5] = ["Todos", "Animados", "Vídeos", "Imágenes", "Programas"];

struct Peek {
    key: String,
    since: Instant,
    show: Option<Show>,
    tried: bool,
}

pub struct Library {
    pub list: Vec<Wallpaper>,
    filter: usize,
    query: TextField,
    scroll: Scroll,
    /// Stills of the scenes, made one per frame.
    scenes: HashMap<String, Image>,
    /// The frame that drew the last of them.
    drew: f64,
    /// The one under the pointer, playing.
    peek: Option<Peek>,
    pub tuning: bool,
    /// Which screen the clicks are for, when there are several.
    screen: usize,
    importing: usize,
}

pub fn everything(store: &Store) -> Vec<Wallpaper> {
    let mut v = lib::scan(&store.settings.library());
    // The web ones of 1.x have their scene.
    v.retain(|w| scenes::from_old(&w.dir.file_name().unwrap_or_default().to_string_lossy()).is_none());
    v.extend(scenes::SCENES.iter().map(|s| Wallpaper::scene(s.id, s.title)));
    v
}

impl Library {
    pub fn new(store: &Store) -> Library {
        Library { list: everything(store), filter: 0, query: Default::default(), scroll: Default::default(), scenes: Default::default(), drew: -1.0, peek: None, tuning: false, screen: 0, importing: 0 }
    }

    pub fn refresh(&mut self, store: &Store) {
        self.list = everything(store);
    }

    pub fn thumb(&mut self, ui: &mut Ui, w: &Wallpaper) -> Option<Image> {
        if w.kind == What::Scene {
            let id = w.file.to_string_lossy().into_owned();
            if let Some(i) = self.scenes.get(&id) {
                return Some(i.clone());
            }
            // One each frame, so the window never stops to draw them all.
            if self.drew != ui.time {
                self.drew = ui.time;
                let gpu = velvet_shell::gpu();
                let mut d = Data::sample();
                d.music.cover = None;
                let img = scenes::find(&id).and_then(|s| scenes::Player::new(&gpu, s).ok()?.still(760, 428, &d).ok());
                if let Some(i) = img {
                    self.scenes.insert(id, i);
                }
            }
            ui.animate();
            return None;
        }
        let p = if w.kind.is_program() { w.thumb.clone()? } else { w.file.clone() };
        apps::thumbnail(&p.to_string_lossy(), 480).or_else(|| w.thumb.as_ref().and_then(|t| apps::thumbnail(&t.to_string_lossy(), 480)))
    }

    /// Copies files into the library without stopping the window.
    pub fn import(&mut self, files: Vec<PathBuf>, store: &Store) {
        self.importing += files.len();
        let dir = store.settings.library();
        sys::spawn(move || {
            for f in files {
                let zip = f.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip"));
                let r = if zip { lib::import_zip(&dir, &f) } else { lib::import(&dir, &f) }.map(|w| (w.key(), nice(&w.title))).map_err(|e| format!("{}: {e}", f.file_name().unwrap_or_default().to_string_lossy()));
                post(move || {
                    kit::later(move |app| {
                        app.library.importing = app.library.importing.saturating_sub(1);
                        app.library.refresh(&app.store);
                        match r {
                            Ok((key, title)) => {
                                let put = (key, title.clone());
                                app.offer(format!("{title} está en tu biblioteca"), Some(("Ponerlo".into(), Box::new(move |app: &mut App| app.store.show(&put.0, &put.1, None)))));
                            }
                            Err(e) => app.say(e),
                        }
                    })
                });
            }
        });
    }
}

fn fits(w: &Wallpaper, filter: usize) -> bool {
    match filter {
        1 => w.kind == What::Scene,
        2 => matches!(w.kind, What::Video | What::VideoStream | What::Gif),
        3 => w.kind == What::Picture,
        4 => w.kind.is_program(),
        _ => true,
    }
}

pub fn paint(app: &mut App, ui: &mut Ui, r: Rect, look: &Look) {
    let ink = look.ink;
    if !ui.dropped.is_empty() {
        let files = std::mem::take(&mut ui.dropped);
        app.library.import(files, &app.store);
    }
    let view = rect(r.x, 0.0, r.w - 6.0, r.h);
    let id = ui::id("library");
    let off = ui.scrolled(id, &app.library.scroll);
    ui.clip(view);
    let (x, w) = (r.x + 6.0, r.w - 34.0);
    let mut y = TOP - off;
    let big = ui.on(ui::id("tuning"), app.library.tuning);
    let h = (w * 0.36).clamp(250.0, 380.0) + big * 96.0;
    hero(app, ui, rect(x, y, w, h), look, big);
    y += h + 20.0;

    // What to see, and what to look for.
    let l = &mut app.library;
    let (pick, end) = tabs(ui, "filter", x + 4.0, y, &FILTERS, l.filter, ink);
    if let Some(i) = pick {
        l.filter = i;
        l.scroll.to = l.scroll.to.min(h);
    }
    let add = ui.button_width("Añadir", "\u{E710}");
    if ui.button(ui::id("add"), rect(x + w - add, y, add, 34.0), "Añadir", "\u{E710}", Kind::Primary, ink) {
        files::pick(files::What::Wallpapers, true, |v| kit::later(move |app| app.library.import(v, &app.store)));
    }
    let sw = (w - add - 14.0 - (end - x)).clamp(120.0, 230.0);
    kit::search(ui, "find wallpaper", rect(x + w - add - 12.0 - sw, y, sw, 34.0), &mut l.query, "Buscar", ink);
    y += 52.0;

    let q = velvet_shell::find::plain(&l.query.text);
    let list: Vec<Wallpaper> = l.list.iter().filter(|w| fits(w, l.filter) && (q.is_empty() || velvet_shell::find::plain(&w.title).contains(&q))).cloned().collect();
    if l.importing > 0 {
        ui.c.text("Copiando a tu biblioteca…", rect(x, y, w, 24.0), &Font::ui(13.0), ink.soft(), Align::Left, VAlign::Middle);
        y += 30.0;
    }
    if list.is_empty() {
        let t = if q.is_empty() { "Aquí todavía no hay nada. Arrastra archivos a la ventana o pulsa Añadir." } else { "Ningún fondo se llama así." };
        ui.c.text(t, rect(x, y + 10.0, w, 60.0), &Font::ui(14.0), ink.soft(), Align::Left, VAlign::Top);
        y += 80.0;
    }
    let gap = 14.0;
    let cols = ((w + gap) / (214.0 + gap)).floor().max(2.0);
    let tw = (w - gap * (cols - 1.0)) / cols;
    let th = (tw * 0.6).round();
    let now = app.store.wallpaper();
    let mut over = false;
    for (i, wp) in list.iter().enumerate() {
        let b = rect(x + (i as f32 % cols) * (tw + gap), y + (i as f32 / cols).floor() * (th + gap), tw, th);
        if b.bottom() < 0.0 || b.y > r.h {
            continue;
        }
        over |= tile(app, ui, b, wp, wp.key() == now, look);
    }
    if !over {
        app.library.peek = None;
    }
    y += (list.len() as f32 / cols).ceil() * (th + gap) + 20.0;
    ui.unclip();
    let mut s = app.library.scroll;
    ui.scroll(id, kit::under_title(view), y + off - TOP, &mut s, ink);
    app.library.scroll = s;
}

fn tile(app: &mut App, ui: &mut Ui, b: Rect, w: &Wallpaper, on: bool, look: &Look) -> bool {
    let ink = look.ink;
    let key = w.key();
    let (a, h, p) = ui.pressable(ui::id(("wallpaper", &key)), b);
    let still = app.library.thumb(ui, w);
    let glyph = if w.kind.is_program() { "\u{E756}" } else { "\u{E91B}" };
    photo(ui, still.as_ref(), p, 13.0, glyph, ink);
    if a.hover && !w.kind.is_program() {
        // After a moment on it, it plays.
        let l = &mut app.library;
        if l.peek.as_ref().is_none_or(|p| p.key != key) {
            l.peek = Some(Peek { key: key.clone(), since: Instant::now(), show: None, tried: false });
        }
        let pk = l.peek.as_mut().unwrap();
        let wait = 0.32 - pk.since.elapsed().as_secs_f32();
        if wait > 0.0 {
            ui.after(wait);
        } else if !pk.tried {
            pk.tried = true;
            pk.show = Show::open(&velvet_shell::gpu(), w, (640, 384)).ok();
        }
        if let Some(s) = &mut pk.show {
            let m = ui.mouse.map_or((0.5, 0.5), |(x, y)| ((x - b.x) / b.w, (y - b.y) / b.h));
            let wait = s.tick(m, &Adjust::default(), velvet_core::settings::scaler::UNIFORM_FILL);
            ui.after(wait);
            if let Some(i) = s.image().cloned() {
                let t = ui.spring_from(ui::id(("plays", &key)), 0.0, 1.0, 0.3, 1.0);
                ui.c.cover(&i, p, 13.0, t.min(1.0));
            }
        }
    }
    if h > 0.0 {
        let s = rect(p.x, p.bottom() - 62.0, p.w, 62.0);
        ui.c.layer_round(p, 13.0, 1.0);
        ui.c.fill(s, 0.0, Paint::down(s, Color::BLACK.a(0.0), Color::BLACK.a(0.72 * h)));
        ui.c.unlayer();
        ui.c.text(&nice(&w.title), rect(p.x + 13.0, p.bottom() - 34.0, p.w - 80.0, 24.0), &Font::ui(13.5).weight(600), Color::WHITE.a(h), Align::Left, VAlign::Middle);
        ui.c.text(w.kind.label(), rect(p.x, p.bottom() - 34.0, p.w - 13.0, 24.0), &Font::ui(12.0), Color::WHITE.a(0.75 * h), Align::Right, VAlign::Middle);
    }
    let t = ui.on(ui::id(("in use", &key)), on);
    if t > 0.0 {
        ui.c.stroke(p.inset(-4.0), 17.0, 2.5, ink.accent.a(t));
        let c = rect(p.right() - 34.0, p.y + 10.0, 24.0, 24.0);
        ui.c.circle(c.cx(), c.cy(), 12.0 * t, ink.accent);
        ui.c.icon("\u{E73E}", c, 11.0, ink.accent.ink().a(t));
    }
    if a.clicked {
        let several = app.store.screens.len() > 1;
        let to = app.store.screens.get(app.library.screen.wrapping_sub(1)).filter(|_| several).map(|s| s.id.clone());
        app.store.show(&key, &w.title, to);
    }
    if a.right && let Some((x, y)) = ui.mouse {
        options(app, rect(x, y, 1.0, 1.0), w, on, look);
    }
    a.hover
}

fn options(app: &App, at: Rect, w: &Wallpaper, on: bool, look: &Look) {
    let mut v = vec![Entry::Title(nice(&w.title), None)];
    let screens = &app.store.screens;
    if screens.len() > 1 {
        for (i, s) in screens.iter().enumerate() {
            let (id, key, title) = (s.id.clone(), w.key(), w.title.clone());
            let name = format!("Poner en la pantalla {}{}", i + 1, if s.primary { " (principal)" } else { "" });
            v.push(Entry::check(name, s.wallpaper == key, move || {
                let (id, key, title) = (id.clone(), key.clone(), title.clone());
                kit::later(move |app| app.store.show(&key, &title, Some(id)));
            }));
        }
        v.push(Entry::Line);
    }
    {
        let (key, title) = (w.key(), w.title.clone());
        v.push(Entry::item("\u{E9E9}", "Ajustar", move || {
            let (key, title) = (key.clone(), title.clone());
            kit::later(move |app| {
                if app.store.wallpaper() != key {
                    app.store.show(&key, &title, None);
                }
                app.library.tuning = true;
                app.library.scroll.to = 0.0;
            });
        }));
    }
    if w.kind != What::Scene {
        let one = |f: fn(&mut App, Wallpaper)| {
            let w = w.clone();
            move || {
                let w = w.clone();
                kit::later(move |app| f(app, w));
            }
        };
        v.push(Entry::item("\u{E8AC}", "Cambiar el nombre", one(rename)));
        v.push(Entry::item("\u{E8B7}", "Abrir su carpeta", one(|_, w| velvet_shell::open(&w.dir.to_string_lossy()))));
        if !w.kind.is_program() {
            v.push(Entry::item("\u{E72D}", "Exportar para compartir", one(export)));
        }
        v.push(Entry::Line);
        v.push(if on { Entry::item("\u{E74D}", "Quitar (está puesto ahora)", || ()) } else { Entry::item("\u{E74D}", "Quitar de la biblioteca", one(remove)) });
    }
    kit::menu(at, look, v);
}

fn rename(app: &mut App, w: Wallpaper) {
    app.dialog = Some(Dialog {
        title: "Cambiar el nombre".into(),
        text: "Solo cambia cómo se llama en tu biblioteca.".into(),
        field: Some(TextField::new(&nice(&w.title))),
        yes: "Guardar".into(),
        done: Box::new(move |app, name| {
            let name = name.trim().to_owned();
            if !name.is_empty() {
                let info = lib::Info { title: Some(name), ..w.info };
                if let Err(e) = lib::write_info(&w.dir, &info) {
                    app.say(format!("No se pudo guardar: {e}"));
                }
                app.library.refresh(&app.store);
            }
        }),
    });
}

fn export(_: &mut App, w: Wallpaper) {
    files::pick(files::What::Folder, false, move |v| {
        let Some(dir) = v.into_iter().next() else { return };
        sys::spawn(move || {
            let name: String = nice(&w.title).chars().map(|c| if "\\/:*?\"<>|".contains(c) { '_' } else { c }).collect();
            let to = dir.join(format!("{name}.zip"));
            let r = if to.exists() { Err(std::io::Error::other("ya existe un archivo con ese nombre")) } else { lib::export_zip(&w, &to) };
            post(move || kit::later(move |app| app.say(match r {
                Ok(()) => format!("Guardado como {name}.zip"),
                Err(e) => format!("No se pudo exportar: {e}"),
            })));
        });
    });
}

fn remove(app: &mut App, w: Wallpaper) {
    app.dialog = Some(Dialog {
        title: "Quitar de la biblioteca".into(),
        text: format!("{} irá a la papelera de reciclaje. Si lo copiaste de otra carpeta, el original sigue allí.", nice(&w.title)),
        field: None,
        yes: "Quitar".into(),
        done: Box::new(move |app, _| {
            let r = lib::delete(&app.store.settings.library(), &w, sys::files::to_bin);
            app.say(match r {
                Ok(()) => "Está en la papelera".into(),
                Err(e) => format!("No se pudo quitar: {e}"),
            });
            app.library.refresh(&app.store);
        }),
    });
}

/// The wallpaper in use.
fn hero(app: &mut App, ui: &mut Ui, r: Rect, look: &Look, big: f32) {
    let key = app.store.wallpaper();
    let current = app.library.list.iter().find(|w| w.key() == key).cloned();
    ui.c.shadow(r, 20.0, 30.0, 12.0, Color::BLACK.a(if look.dark() { 0.32 } else { 0.16 }));
    photo(ui, app.wall.image(), r, 20.0, "\u{E91B}", look.ink);
    let ink = Ink::new(Color::WHITE, look.ink.accent);
    let s = rect(r.x, r.bottom() - 130.0, r.w, 130.0);
    ui.c.layer_round(r, 20.0, 1.0);
    ui.c.fill(s, 0.0, Paint::Linear((0.0, s.y), (0.0, s.bottom()), vec![(0.0, Color::BLACK.a(0.0)), (0.55, Color::BLACK.a(0.34)), (1.0, Color::BLACK.a(0.66))]));
    ui.c.unlayer();
    let title = app.store.screens.iter().find(|s| s.primary).map(|s| s.title.clone()).filter(|t| !t.is_empty()).or(current.as_ref().map(|w| w.title.clone())).unwrap_or_default();
    ui.c.text(&nice(&title), rect(r.x + 26.0, r.bottom() - 74.0, r.w - 330.0, 38.0), &Font::new(kit::DISPLAY, 28.0, 680), Color::WHITE, Align::Left, VAlign::Middle);
    let under = match current.as_ref().map(|w| w.kind) {
        Some(k) if k.is_program() => "Programa. Se ve en movimiento en el escritorio".to_owned(),
        Some(k) => k.label().to_owned(),
        None => String::new(),
    };
    ui.c.text(&under, rect(r.x + 27.0, r.bottom() - 38.0, 400.0, 20.0), &Font::ui(13.0), Color::WHITE.a(0.8), Align::Left, VAlign::Middle);
    if app.store.screens.len() > 1 {
        let names: Vec<String> = std::iter::once("Todas".into()).chain((1..=app.store.screens.len()).map(|i| i.to_string())).collect();
        let v: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
        let b = rect(r.x + 18.0, r.y + 18.0, 74.0 * v.len() as f32, 32.0);
        ui.c.fill(b, 16.0, Color::BLACK.a(0.42));
        if let Some(i) = ui.segmented(ui::id("screens"), b, &v, app.library.screen, ink) {
            app.library.screen = i;
        }
    }
    let y = r.bottom() - 58.0;
    let w = ui.button_width("Ajustar", "\u{E9E9}");
    let b = rect(r.right() - 24.0 - w, y, w, 36.0);
    ui.c.fill(b, 10.0, Color::BLACK.a(0.30));
    if ui.button(ui::id("tune"), b, if app.library.tuning { "Listo" } else { "Ajustar" }, if app.library.tuning { "\u{E73E}" } else { "\u{E9E9}" }, Kind::Plain, ink) {
        app.library.tuning = !app.library.tuning;
    }
    if big > 0.01 {
        tuning(app, ui, r, ink, big, current.as_ref());
    }
}

/// Light, colour and movement of the wallpaper in use. The desktop follows as it is moved.
fn tuning(app: &mut App, ui: &mut Ui, r: Rect, ink: Ink, big: f32, w: Option<&Wallpaper>) {
    let p = rect(r.right() - 24.0 - 316.0, r.y + 22.0, 316.0, r.h - 22.0 - 74.0);
    ui.c.layer(None, big);
    ui.c.fill(p, 16.0, Color::hex(0x101014).a(0.74));
    let was = app.store.adjust;
    let mut a = was;
    let video = w.is_some_and(|w| w.kind == What::Video);
    let still = w.is_some_and(|w| w.kind == What::Picture);
    let mut rows: Vec<(&str, f32, String, fn(&mut Adjust, f32))> = vec![
        ("Brillo", (a.brightness + 1.0) / 2.0, signed(a.brightness * 100.0, ""), |a, k| a.brightness = near(k * 2.0 - 1.0)),
        ("Contraste", (a.contrast + 1.0) / 2.0, signed(a.contrast * 100.0, ""), |a, k| a.contrast = near(k * 2.0 - 1.0)),
        ("Color", (a.saturation + 1.0) / 2.0, signed(a.saturation * 100.0, ""), |a, k| a.saturation = near(k * 2.0 - 1.0)),
        ("Tono", a.hue + 0.5, signed(a.hue * 360.0, "°"), |a, k| a.hue = near(k * 2.0 - 1.0) / 2.0),
        ("Desenfoque", a.blur, format!("{:.0}", a.blur * 100.0), |a, k| a.blur = k),
    ];
    if !still {
        // Half speed at a quarter of the way, normal in the middle, double at the end.
        rows.push(("Velocidad", (a.speed.log2() + 2.0) / 3.0, format!("{:.2}x", a.speed), |a, k| a.speed = if (k - 2.0 / 3.0).abs() < 0.03 { 1.0 } else { (k * 3.0 - 2.0).exp2() }));
    }
    if video {
        rows.push(("Volumen", a.volume, format!("{:.0}", a.volume * 100.0), |a, k| a.volume = k));
    }
    let step = ((p.h - 52.0) / rows.len() as f32).min(38.0);
    for (i, (name, v, text, set)) in rows.into_iter().enumerate() {
        let l = rect(p.x + 18.0, p.y + 10.0 + i as f32 * step, p.w - 36.0, step);
        ui.c.text(name, l, &Font::ui(12.5).weight(550), ink.text, Align::Left, VAlign::Middle);
        ui.c.text(&text, l, &Font::ui(12.0), ink.soft(), Align::Right, VAlign::Middle);
        if let Some(k) = ui.slider(ui::id(("tune", name)), rect(l.x + 84.0, l.y, l.w - 136.0, l.h), v, ink) {
            set(&mut a, k);
        }
    }
    if ui.button(ui::id("untune"), rect(p.x + 14.0, p.bottom() - 40.0, p.w - 28.0, 30.0), "Dejarlo como era", "\u{E7A7}", Kind::Ghost, ink) {
        a = Adjust::default();
    }
    ui.c.unlayer();
    if a != was {
        app.store.tune(a);
    }
}

fn signed(v: f32, unit: &str) -> String {
    if v.round() == 0.0 { format!("0{unit}") } else { format!("{v:+.0}{unit}") }
}

/// The middle is easy to find.
fn near(v: f32) -> f32 {
    if v.abs() < 0.035 { 0.0 } else { v }
}

/// So other pages can put one too.
pub fn put_scene(app: &mut App, id: &str) {
    if let Some(s) = scenes::find(id) {
        app.store.show(&format!("scene:{id}"), s.title, None);
    }
}
