//! Mods: the list at the left, and the one chosen with its real piece drawn above its options.
use crate::kit::{self, DISPLAY, Look, Rows};
use crate::preview::{self, Shots, What};
use crate::store::{ISLAND as SAVE_ISLAND, MODS};
use crate::{App, TOP};
use serde_json::json;
use velvet_core::island::{Island, Pod, PodApp};
use velvet_core::mods::*;
use velvet_core::widgets::Placed;
use velvet_gfx::controls::{Kind, Scroll, TextField};
use velvet_gfx::{Align, Color, Font, Image, Rect, Ui, VAlign, rect, ui};
use velvet_shell::island::{self as isle, State};
use velvet_shell::sys::files;
use velvet_shell::widget_editor::{Pick, programs};
use velvet_shell::{apps, skin};

pub const ISLAND: &str = "island";
pub const SETS: &str = "sets";

const GROUPS: &[(&str, &[&str])] = &[
    ("Barra y menús", &[TASKBAR, START, CONTROL, ISLAND]),
    ("Ventanas", &[SWITCHER, ZONES, FOCUS, MOVER, ON_TOP, EXPLORER, SCREENFX]),
    ("Escritorio", &[DESKMENU, TOASTS, OSD, CURSORS, CORNERS, ICONS]),
    ("Herramientas", &[CLIPBOARD, CAPTURE, COLOR, TIMER]),
    ("Ayuda", &[GUIDE, KEYS, AWAKE]),
];

/// Whole looks, in their own page.
const WHOLE: &[(&str, &[&str])] = &[("Temas completos", &[SETS]), ("Interfaz completa", &[DESKTOP, GLASSOS])];

/// Whether it belongs to the page of themes.
pub fn is_theme(id: &str) -> bool {
    WHOLE.iter().any(|g| g.1.contains(&id))
}

/// What the little bars leave out, to be seen larger.
pub const FEW: [&str; 7] = ["search", "network", "battery", "date", "hidden", "desktop", "volume"];

struct Before {
    mods: Vec<Mod>,
    island: Island,
    widgets: Vec<Placed>,
    wallpaper: String,
}

#[derive(Default)]
pub struct Mods {
    at: String,
    list: Scroll,
    scroll: Scroll,
    palette: Option<&'static str>,
    pub shots: Shots,
    /// The bubble of the island being edited, with its texts.
    pod: Option<String>,
    title: TextField,
    find: TextField,
}

impl Mods {
    pub fn select(&mut self, id: &str) {
        // What arrives from outside may not exist.
        self.at = if GROUPS.iter().chain(WHOLE).any(|g| g.1.contains(&id)) { id.into() } else { String::new() };
        self.scroll = Scroll::default();
        self.palette = None;
    }
}

fn head_of(id: &str) -> (&'static str, &'static str, &'static str) {
    match id {
        SETS => ("Conjuntos listos", "\u{E790}", "Barra, menús, isla, widgets y fondo que combinan entre sí. Se ponen de una vez y se pueden deshacer."),
        ISLAND => ("Isla dinámica", "\u{EC4F}", "Vive arriba, en el centro. Muestra la música, el volumen y los avisos, y a sus lados puedes poner burbujas con apps, canciones o una foto."),
        id => info_of(id).map(|i| (i.name, i.glyph, i.about)).unwrap_or_default(),
    }
}

pub fn paint(app: &mut App, ui: &mut Ui, r: Rect, look: &Look) {
    let ink = look.ink;
    let whole = app.page == crate::Page::Themes;
    let groups = if whole { WHOLE } else { GROUPS };
    if app.mods.at.is_empty() || is_theme(&app.mods.at) != whole {
        app.mods.select(groups[0].1[0]);
    }
    app.mods.shots.frame();
    // ---------- The list ----------
    let left = rect(r.x, TOP, 268.0, r.h - TOP);
    let id = ui::id("mods");
    let mut y = left.y - ui.scrolled(id, &app.mods.list);
    let y0 = y;
    ui.clip(left);
    for (title, ids) in groups {
        if !title.is_empty() {
            ui.c.text(title, rect(left.x + 14.0, y + 12.0, 200.0, 24.0), &Font::ui(12.5).weight(600), ink.soft(), Align::Left, VAlign::Middle);
            y += 40.0;
        }
        for m in *ids {
            let b = rect(left.x + 2.0, y, left.w - 14.0, 42.0);
            y += 44.0;
            let (name, glyph, _) = head_of(m);
            let (a, h, _) = ui.pressable(ui::id(("mod", m)), b);
            let on = ui.on(ui::id(("mod on", m)), app.mods.at == *m);
            ui.c.fill(b, 11.0, ink.text.fade(0.05 * h.max(on) + 0.05 * on));
            ui.c.icon(glyph, rect(b.x + 12.0, b.y, 20.0, b.h), 16.0, ink.text.fade(0.75).mix(ink.accent, on));
            ui.c.text(name, rect(b.x + 42.0, b.y, b.w - 98.0, b.h), &Font::ui(13.5).weight(if on > 0.5 { 600 } else { 480 }), ink.text.fade(0.82 + 0.18 * on), Align::Left, VAlign::Middle);
            if *m != SETS {
                let was = is_on(app, m);
                if ui.switch(ui::id(("flip", m)), rect(b.right() - 52.0, b.y + 6.0, 46.0, 30.0), was, ink) {
                    flip(app, m, !was);
                    if !was {
                        app.mods.select(m);
                    }
                }
            }
            if a.clicked {
                app.mods.select(m);
            }
        }
    }
    ui.unclip();
    let mut s = app.mods.list;
    ui.scroll(id, left, y - y0 + 16.0, &mut s, ink);
    app.mods.list = s;

    // ---------- The one chosen ----------
    let at = app.mods.at.clone();
    let view = rect(left.right() + 6.0, 0.0, r.right() - left.right() - 12.0, r.h);
    let id = ui::id(("mod page", &at));
    let off = ui.scrolled(id, &app.mods.scroll);
    let (x, w) = (view.x + 10.0, view.w - 36.0);
    ui.clip(view);
    let mut y = TOP - off;
    let (name, _, about) = head_of(&at);
    ui.c.text(name, rect(x, y, w - 70.0, 36.0), &Font::new(DISPLAY, 26.0, 680), ink.text, Align::Left, VAlign::Middle);
    if at != SETS {
        let was = is_on(app, &at);
        if ui.switch(ui::id("flip this"), rect(x + w - 60.0, y, 60.0, 36.0), was, ink) {
            flip(app, &at, !was);
        }
    }
    let f = Font::ui(13.5).wrap().lead(1.4);
    let h = ui.c.measure(about, &f, w - 70.0).1;
    ui.c.text(about, rect(x, y + 42.0, w - 70.0, h + 4.0), &f, ink.soft(), Align::Left, VAlign::Top);
    y += 42.0 + h + 18.0;
    // The wheel moves the page, never what is under it.
    let wheel = std::mem::take(&mut ui.wheel);
    y = match at.as_str() {
        SETS => sets(app, ui, x, y, w, look),
        ISLAND => island(app, ui, x, y, w, look),
        _ => one(app, ui, &at, x, y, w, look),
    };
    ui.wheel = wheel;
    ui.unclip();
    let mut s = app.mods.scroll;
    ui.scroll(id, kit::under_title(view), y + off + 26.0 - TOP, &mut s, ink);
    app.mods.scroll = s;
}

fn is_on(app: &App, id: &str) -> bool {
    if id == ISLAND { app.store.island.enabled } else { app.store.of(id).is_enabled }
}

fn flip(app: &mut App, id: &str, on: bool) {
    if id == ISLAND {
        app.store.island.enabled = on;
        app.store.touch(SAVE_ISLAND);
        return;
    }
    let other = [DESKTOP, GLASSOS].into_iter().find(|o| *o != id && is_on(app, o));
    app.store.change(id, |m| m.is_enabled = on);
    if on && [DESKTOP, GLASSOS].contains(&id) && let Some(o) = other {
        app.say(format!("{} se apaga: solo cabe una interfaz completa", head_of(o).0));
    }
}

/// The place where the piece is shown.
#[allow(clippy::too_many_arguments)]
fn stage(app: &mut App, ui: &mut Ui, r: Rect, what: &What, zoom: f32, look: &Look) {
    let name = app.store.wallpaper();
    let wall = app.wall.still.clone();
    let img = app.mods.shots.get(ui, "stage", what, wall.as_ref().map(|w| (w, name.as_str())), (r.w, r.h), zoom);
    ui.c.shadow(r, 16.0, 26.0, 10.0, Color::BLACK.a(if look.dark() { 0.3 } else { 0.14 }));
    kit::photo(ui, img.as_ref().or(wall.as_ref()), r, 16.0, "", look.ink);
}

/// Every design drawn small. Returns the one chosen and where it ends.
#[allow(clippy::too_many_arguments)]
fn themes<'a>(app: &mut App, ui: &mut Ui, x: f32, y: f32, w: f32, list: &[(&str, &str)], now: &str, size: (f32, f32, f32), look: &Look, what: impl Fn(&str) -> What<'a>) -> (Option<String>, f32) {
    let ink = look.ink;
    let (least, h, zoom) = size;
    let gap = 12.0;
    let cols = ((w + gap) / (least + gap)).floor().clamp(2.0, 6.0);
    let tw = ((w - gap * (cols - 1.0)) / cols).floor();
    let name = app.store.wallpaper();
    let wall = app.wall.still.clone();
    let mut out = None;
    for (i, (id, label)) in list.iter().enumerate() {
        let b = rect(x + (i as f32 % cols) * (tw + gap), y + (i as f32 / cols).floor() * (h + 34.0), tw, h);
        let (a, over, p) = ui.pressable(ui::id(("theme", id)), Rect { h: h + 24.0, ..b });
        let p = Rect { h: p.h - 24.0, ..p };
        let img = if b.bottom() > 0.0 && b.y < ui.c.h { app.mods.shots.get(ui, &format!("{}{id}", app.mods.at), &what(id), wall.as_ref().map(|w| (w, name.as_str())), (tw, h), zoom) } else { None };
        kit::photo(ui, img.as_ref(), p, 11.0, "", ink);
        let on = ui.on(ui::id(("theme on", id)), *id == now);
        ui.c.stroke(p.inset(-3.0), 14.0, 2.0, ink.accent.a(on));
        ui.c.stroke(p, 11.0, 1.0, ink.text.fade(0.08 + 0.2 * over));
        ui.c.text(label, rect(b.x, b.bottom() + 5.0, b.w, 20.0), &Font::ui(12.5).weight(if on > 0.5 { 620 } else { 450 }), ink.text.fade(0.75 + 0.25 * on), Align::Center, VAlign::Middle);
        if a.clicked {
            out = Some(id.to_string());
        }
    }
    (out, y + (list.len() as f32 / cols).ceil() * (h + 34.0) + 8.0)
}

fn one(app: &mut App, ui: &mut Ui, id: &str, x: f32, mut y: f32, w: f32, look: &Look) -> f32 {
    let was = app.store.of(id);
    let mut m = was.clone();
    let info = info_of(id).unwrap();
    let names: Vec<(&str, &str)> = info.themes.iter().map(|t| (*t, *t)).collect();
    let (tall, zoom, mini) = match id {
        TASKBAR => (if matches!(preview::edge_of(&m), 0 | 2) { 330.0 } else { 210.0 }, 0.62, (168.0, 66.0, 0.60)),
        START => (330.0, 0.50, (200.0, 160.0, 0.235)),
        CONTROL => (330.0, 0.58, (168.0, 160.0, 0.30)),
        DESKTOP | GLASSOS => (330.0, 0.55, (168.0, 100.0, 0.28)),
        EXPLORER => (300.0, 0.62, (140.0, 92.0, 0.2)),
        GUIDE => (290.0, 0.60, (0.0, 0.0, 0.0)),
        ON_TOP => (150.0, 0.9, (0.0, 0.0, 0.0)),
        SWITCHER => (330.0, 0.6, (190.0, 108.0, 0.16)),
        ZONES => (260.0, 0.5, (140.0, 84.0, 0.2)),
        FOCUS => (260.0, 0.7, (0.0, 0.0, 0.0)),
        DESKMENU => (390.0, 0.88, (0.0, 0.0, 0.0)),
        TOASTS => (250.0, 0.95, (190.0, 112.0, 0.48)),
        OSD => (250.0, 0.9, (150.0, 104.0, 0.42)),
        CURSORS => (190.0, 1.0, (150.0, 70.0, 0.34)),
        CORNERS => (270.0, 0.8, (0.0, 0.0, 0.0)),
        CLIPBOARD => (390.0, 0.68, (0.0, 0.0, 0.0)),
        CAPTURE => (300.0, 0.8, (0.0, 0.0, 0.0)),
        COLOR => (250.0, 0.95, (0.0, 0.0, 0.0)),
        TIMER | KEYS => (150.0, 1.0, (0.0, 0.0, 0.0)),
        _ => (0.0, 0.0, (0.0, 0.0, 0.0)),
    };
    let full = [DESKTOP, GLASSOS].into_iter().find(|d| is_on(app, d));
    if let Some(d) = full.filter(|_| matches!(id, TASKBAR | START | CONTROL)) {
        // Its own pieces take the place of these.
        let b = rect(x, y, w, 44.0);
        ui.c.fill(b, 11.0, look.ink.accent.fade(0.14));
        ui.c.icon("\u{E946}", rect(b.x + 12.0, b.y, 20.0, b.h), 15.0, look.ink.accent);
        ui.c.text(&format!("Ahora manda {}, con sus propias piezas", head_of(d).0), rect(b.x + 42.0, b.y, b.w - 170.0, b.h), &Font::ui(13.0), look.ink.text, Align::Left, VAlign::Middle);
        if ui.button(ui::id("full off"), rect(b.right() - 104.0, b.y + 6.0, 96.0, 32.0), "Apagarlo", "", Kind::Plain, look.ink) {
            flip(app, d, false);
        }
        y += 58.0;
    }
    if tall > 0.0 {
        let what = match id {
            TASKBAR => What::Bar(&m),
            START => What::Start(&m),
            CONTROL => What::Control(&m),
            EXPLORER => What::Explorer(&m),
            GUIDE => What::Guide,
            ON_TOP => What::Pinned,
            DESKTOP | GLASSOS => What::Desktop(&m),
            _ => What::Tool(&m),
        };
        stage(app, ui, rect(x, y, w, tall), &what, zoom, look);
        y += tall + 22.0;
    }
    if mini.0 > 0.0 {
        let base: Vec<Mod> = names.iter().map(|n| Mod { selected_theme: Some(n.0.into()), taskbar_edge: "bottom".into(), taskbar_align: "center".into(), show_labels: false, dock_magnify: Some(false), disabled_parts: if id == TASKBAR { FEW.map(String::from).into() } else { m.disabled_parts.clone() }, ..m.clone() })
            .map(|mut b| {
                // Each one as it would be put: only the chosen one has the person's colours.
                if b.theme() != m.theme() {
                    b.dress(&b.theme().to_owned());
                }
                b
            })
            .collect();
        let (pick, end) = themes(app, ui, x, y, w, &names, m.theme(), mini, look, |t| {
            let m = base.iter().find(|m| m.theme() == t).unwrap();
            match id {
                TASKBAR => What::Bar(m),
                START => What::Start(m),
                CONTROL => What::Control(m),
                EXPLORER => What::Explorer(m),
                DESKTOP | GLASSOS => What::Desktop(m),
                _ => What::Tool(m),
            }
        });
        if let Some(t) = pick.filter(|t| t != m.theme()) {
            m.dress(&t);
        }
        y = end;
    }
    if id == SCREENFX {
        y = effects(app, ui, x, y, w, look);
    }
    let mut open = app.mods.palette;
    let mut rows = Rows::new(ui, *look, rect(x, y, w, 0.0));
    match id {
        TASKBAR => bar_options(&mut rows, &mut m, &mut open),
        START => {
            panel_options(&mut rows, &mut m, &mut open);
            rows.title("Qué muestra");
            for (p, name, about) in [("recent", "Archivos recientes", "Lo último que abriste, debajo de las apps"), ("user", "Tu nombre y tu foto", ""), ("big", "Iconos grandes", "")] {
                part(&mut rows, &mut m, p, name, about);
            }
            rows.text("La tecla Windows y el botón de inicio lo abren. Las apps se anclan desde su botón derecho.");
        }
        CONTROL => {
            panel_options(&mut rows, &mut m, &mut open);
            rows.text("Se abre con Win+A y desde el final de la barra.");
        }
        DESKTOP | GLASSOS => desktop_options(&mut rows, &mut m),
        EXPLORER => {
            rows.title("Color y transparencia");
            if let Some(c) = rows.colors("Tono", "Automático usa el del diseño", &m.bar_color, Color::hex(0x202226), &mut open) {
                m.bar_color = c;
            }
            if let Some(v) = rows.number("Transparencia", "También se aclaran un poco las letras: son la misma ventana", m.glass_blur, (0, 100), " %") {
                m.glass_blur = v;
            }
        }
        SCREENFX | AWAKE | CAPTURE | TIMER => {
            let at = info.themes.iter().position(|t| *t == m.theme()).unwrap_or(0);
            let (name, about) = match id {
                AWAKE => ("Qué no se apaga", ""),
                CAPTURE => ("Teclas", "La segunda opción también ocupa el sitio del recorte de Windows"),
                TIMER => ("Trabajo y descanso", "Se aplica al empezar el siguiente"),
                _ => ("Atajos", ""),
            };
            if let Some(i) = rows.choice(name, about, info.themes, at) {
                m.selected_theme = Some(info.themes[i].into());
            }
        }
        SWITCHER | CLIPBOARD | OSD | DESKMENU | KEYS => glass_options(&mut rows, &mut m, &mut open),
        TOASTS => {
            if !matches!(m.theme(), "Papel" | "Grafito") {
                glass_options(&mut rows, &mut m, &mut open);
            }
            rows.title("Windows");
            if rows.button("Que no salgan dos veces", "Enciende No molestar para que Windows deje de enseñar los suyos", "Abrir Configuración") {
                velvet_shell::open("ms-settings:notifications");
            }
            rows.text("Mientras esté encendido, la isla no los repite.");
        }
        FOCUS => {
            if let Some(v) = rows.number("Oscuridad", "", m.glass_blur, (0, 100), " %") {
                m.glass_blur = v;
            }
        }
        CURSORS => {
            if let Some(v) = rows.number("Tamaño", "", if m.panel_size > 0 { m.panel_size } else { 100 }, (80, 200), " %") {
                m.panel_size = v;
            }
            rows.text("Los de espera siguen siendo los de Windows, que se mueven.");
        }
        CORNERS => {
            rows.title("Qué hace cada una");
            for (key, name, first) in CORNER_KEYS {
                if let Some(v) = pick(&mut rows, name, "", CORNER_ACTIONS, m.choice(key).unwrap_or(first)) {
                    m.choose(key, &v);
                }
            }
            rows.text("Hay que quedarse un momento en la esquina. Con un juego o un vídeo a pantalla completa no hacen nada.");
        }
        ON_TOP => rows.text("Funciona en cualquier programa, salvo en los que se abrieron como administrador."),
        _ => {}
    }
    if id == TIMER {
        glass_options(&mut rows, &mut m, &mut open);
    }
    y = rows.y;
    app.mods.palette = open;
    if m != was {
        let on = m.is_enabled;
        app.store.change(id, |x| *x = m);
        if !on && ui.window_focus {
            // A change in something that is off would not be seen anywhere.
            app.offer(format!("{} está apagado", info.name), Some(("Encender".into(), { let id = id.to_owned(); Box::new(move |app: &mut App| flip(app, &id, true)) })));
        }
    }
    y
}

fn part(rows: &mut Rows, m: &mut Mod, p: &str, name: &str, about: &str) {
    let on = !m.disabled_parts.iter().any(|x| x == p);
    if rows.switch(name, about, on) {
        if on { m.disabled_parts.push(p.into()) } else { m.disabled_parts.retain(|x| x != p) }
    }
}

fn pick(rows: &mut Rows, name: &str, about: &str, list: &[(&str, &str)], now: &str) -> Option<String> {
    let names: Vec<&str> = list.iter().map(|l| l.1).collect();
    let at = list.iter().position(|l| l.0 == now).unwrap_or(0);
    rows.choice(name, about, &names, at).map(|i| list[i].0.into())
}

fn bar_options(rows: &mut Rows, m: &mut Mod, open: &mut Option<&'static str>) {
    let solid = matches!(m.theme(), "Lisa" | "Línea" | "Relieve");
    rows.title("Color");
    if let Some(c) = rows.colors("Color de la barra", if solid { "Automático es gris grafito" } else { "Tiñe el cristal. Automático lo deja sin color" }, &m.bar_color, if solid { skin::Skin::GRAPHITE } else { Color::hex(0x9AA0AA) }, open) {
        m.bar_color = c;
    }
    if solid && m.theme() != "Relieve" {
        if let Some(v) = rows.number("Opacidad", "", m.bar_opacity, (0, 100), " %") {
            m.bar_opacity = v;
        }
    } else if !solid && let Some(v) = rows.number("Opacidad del cristal", "Menos deja ver más el fondo", m.glass_blur, (0, 100), " %") {
        m.glass_blur = v;
    }
    if let Some(c) = rows.colors("Color de las marcas", "La raya de los programas abiertos y el botón de inicio", &m.bar_accent, skin::accent(), open) {
        m.bar_accent = c;
    }
    rows.title("Sitio y tamaño");
    if let Some(e) = pick(rows, "Lado de la pantalla", "", &[("bottom", "Abajo"), ("top", "Arriba"), ("left", "Izquierda"), ("right", "Derecha")], if m.taskbar_edge == "auto" { "bottom" } else { &m.taskbar_edge }) {
        m.taskbar_edge = e;
    }
    if let Some(e) = pick(rows, "Programas", "", &[("start", "Al inicio"), ("center", "En el centro"), ("end", "Al final")], &m.taskbar_align) {
        m.taskbar_align = e;
    }
    let size = if m.bar_size > 0 { m.bar_size } else { 48 };
    if let Some(v) = rows.number("Grosor", "", size, (36, 80), " px") {
        m.bar_size = v;
    }
    if (matches!(m.theme(), "Isla" | "Tres islas" | "Cápsulas" | "Relieve"))
        && let Some(v) = rows.number("Esquinas", "", m.bar_radius, (0, 40), " px")
    {
        m.bar_radius = v;
    }
    if rows.switch("Reloj e iconos al principio", "Pasa el final de la barra al otro lado", m.tray_at_start == Some(true)) {
        m.tray_at_start = Some(m.tray_at_start != Some(true));
    }
    rows.title("Comportamiento");
    if rows.switch("Ocultarla sola", "Aparece al acercar el puntero a su borde", m.autohide) {
        m.autohide = !m.autohide;
    }
    if rows.switch("Nombres junto a los iconos", "", m.show_labels) {
        m.show_labels = !m.show_labels;
    }
    if rows.switch("En todas las pantallas", "", m.all_monitors) {
        m.all_monitors = !m.all_monitors;
    }
    rows.title("Qué muestra");
    for (p, name, about) in [
        ("start", "Botón de inicio", ""),
        ("search", "Buscar", ""),
        ("network", "Red", ""),
        ("volume", "Volumen", "La rueda del ratón sobre él lo sube y lo baja"),
        ("battery", "Batería", ""),
        ("clock", "Reloj", ""),
        ("date", "Fecha", ""),
        ("hidden", "Iconos ocultos", "Abre los que los programas dejan junto al reloj"),
        ("desktop", "Mostrar el escritorio", "La esquina del final"),
    ] {
        part(rows, m, p, name, about);
    }
    if rows.switch("Segundos en el reloj", "", m.show_seconds) {
        m.show_seconds = !m.show_seconds;
    }
}

fn panel_options(rows: &mut Rows, m: &mut Mod, open: &mut Option<&'static str>) {
    glass_options(rows, m, open);
    if let Some(v) = rows.number("Tamaño", "", if m.panel_size > 0 { m.panel_size } else { 100 }, (70, 130), " %") {
        m.panel_size = v;
    }
}

fn glass_options(rows: &mut Rows, m: &mut Mod, open: &mut Option<&'static str>) {
    rows.title("Color");
    if let Some(c) = rows.colors("Tinte", "Automático deja el del diseño", &m.bar_color, Color::hex(0x9AA0AA), open) {
        m.bar_color = c;
    }
    if let Some(v) = rows.number("Opacidad", "Menos deja ver más el fondo", m.glass_blur, (0, 100), " %") {
        m.glass_blur = v;
    }
}

fn desktop_options(rows: &mut Rows, m: &mut Mod) {
    let velvet = m.id == DESKTOP;
    rows.title("Aspecto");
    if velvet {
        let names: Vec<&str> = ACCENTS.iter().map(|a| a.0).collect();
        let at = ACCENTS.iter().position(|a| a.0 == m.desk_accent).unwrap_or(0);
        if let Some(i) = rows.choice("Color de acento", "", &names, at) {
            m.desk_accent = ACCENTS[i].0.into();
        }
    } else {
        if let Some(v) = rows.number("Opacidad del cristal", "", m.glass_blur, (0, 100), " %") {
            m.glass_blur = v;
        }
        if rows.switch("Poner su fondo", "Dunas con el claro, aurora con el oscuro. Al apagarlo vuelve el tuyo", m.apply_theme_wallpaper != Some(false)) {
            m.apply_theme_wallpaper = Some(m.apply_theme_wallpaper == Some(false));
        }
    }
    if rows.switch("Windows en claro u oscuro, a juego", "", m.sync_windows_theme != Some(false)) {
        m.sync_windows_theme = Some(m.sync_windows_theme == Some(false));
    }
    if rows.switch("Barra superior", "", m.show_top_bar != Some(false)) {
        m.show_top_bar = Some(m.show_top_bar == Some(false));
    }
    rows.title("Dock");
    if let Some(v) = rows.number("Tamaño de los iconos", "", m.dock_icon_size as i32, (32, 72), " px") {
        m.dock_icon_size = v as f64;
    }
    if rows.switch("Aumento al pasar", "", m.dock_magnify != Some(false)) {
        m.dock_magnify = Some(m.dock_magnify == Some(false));
    }
    if rows.switch("Ocultarlo solo", "Aparece al acercar el puntero abajo", m.autohide) {
        m.autohide = !m.autohide;
    }
    if rows.switch("Minimizar en su icono", "", m.minimize_to_dock == Some(true)) {
        m.minimize_to_dock = Some(m.minimize_to_dock != Some(true));
    }
    if !velvet {
        rows.text("Alt+Espacio abre la búsqueda rápida.");
    }
}

fn effects(app: &mut App, ui: &mut Ui, x: f32, y: f32, w: f32, look: &Look) -> f32 {
    let (gap, name, wall) = (12.0, app.store.wallpaper(), app.wall.still.clone());
    let tw = (w - 2.0 * gap) / 3.0;
    let h = (tw * 9.0 / 16.0).round();
    for (i, t) in ["Corte de espada", "Agujero negro", "Cenizas"].into_iter().enumerate() {
        let b = rect(x + i as f32 * (tw + gap), y, tw, h);
        let img = app.mods.shots.get(ui, &format!("fx{i}"), &What::Effect(i), wall.as_ref().map(|w| (w, name.as_str())), (tw, h), 1.0);
        kit::photo(ui, img.as_ref(), b, 13.0, "\u{E945}", look.ink);
        ui.c.text(t, rect(b.x, b.bottom() + 8.0, b.w - 90.0, 32.0), &Font::ui(13.5).weight(600), look.ink.text, Align::Left, VAlign::Middle);
        if ui.button(ui::id(("try", i)), rect(b.right() - 84.0, b.bottom() + 8.0, 84.0, 32.0), "Probar", "", Kind::Plain, look.ink) {
            kit::tell(json!({ "do": "fx", "n": i }));
        }
    }
    y + h + 60.0
}

// ---------- The island ----------

fn island(app: &mut App, ui: &mut Ui, x: f32, mut y: f32, w: f32, look: &Look) -> f32 {
    let was = app.store.island.clone();
    let mut c = was.clone();
    stage(app, ui, rect(x, y, w, 190.0), &What::Island(&c, State::Player), 0.72, look);
    y += 212.0;
    let list: Vec<(&str, &str)> = isle::THEMES.iter().map(|t| (t.0, t.1)).collect();
    let base: Vec<Island> = list.iter().map(|t| Island { theme: t.0.into(), pods: vec![], ..c.clone() }).collect();
    let (theme, end) = themes(app, ui, x, y, w, &list, &c.theme, (138.0, 54.0, 0.46), look, |t| What::Island(base.iter().find(|b| b.theme == t).unwrap(), State::Mini));
    if let Some(t) = theme {
        c.theme = t;
    }
    let mut open = app.mods.palette;
    let mut rows = Rows::new(ui, *look, rect(x, end, w, 0.0));
    rows.title("Aspecto");
    if c.theme == "personalizado"
        && let Some(n) = rows.colors("Tu color", "", &c.color, Color::hex(0x7A5CFF), &mut open)
    {
        c.color = if n.is_empty() { "#7A5CFF".into() } else { n };
    }
    if c.theme == "cristal"
        && let Some(v) = rows.number("Opacidad del cristal", "", c.glass_opacity, (0, 100), " %")
    {
        c.glass_opacity = v;
    }
    if rows.switch("Todo unido", "Las burbujas se pegan a la isla y forman una sola pieza", c.joined) {
        c.joined = !c.joined;
    }
    rows.title("Comportamiento");
    if let Some(n) = pick(&mut rows, "Avisos de las apps", "", &[("both", "Isla y Windows"), ("island", "Solo la isla"), ("windows", "Solo Windows")], &c.notifications_mode) {
        c.notifications_mode = n;
    }
    if rows.switch("Seguir visible a pantalla completa", "Encima de vídeos y juegos", c.keep_on_fullscreen) {
        c.keep_on_fullscreen = !c.keep_on_fullscreen;
    }
    if rows.switch("Guardada arriba", "Solo asoma su borde; un clic la saca", c.hidden) {
        c.hidden = !c.hidden;
    }
    rows.title("Burbujas");
    app.mods.palette = open;
    y = rows.y;
    y = pods(app, ui, x, y, w, &mut c, look);
    if c != was {
        app.store.island = c;
        app.store.touch(SAVE_ISLAND);
    }
    y
}

const EACH_SIDE: usize = 4;

fn pod_kind(k: &str) -> (&'static str, &'static str) {
    match k {
        "music" => ("\u{EC4F}", "Música"),
        "photo" => ("\u{E91B}", "Foto"),
        "whatsapp" => ("\u{E8BD}", "WhatsApp"),
        _ => ("\u{ECAA}", "Apps"),
    }
}

/// The bubbles at each side: what they are, their order and what they hold.
fn pods(app: &mut App, ui: &mut Ui, x: f32, mut y: f32, w: f32, c: &mut Island, look: &Look) -> f32 {
    let ink = look.ink;
    let half = (w - 24.0) / 2.0;
    let mut low = y;
    for (n, (side, title)) in [("left", "A la izquierda"), ("right", "A la derecha")].into_iter().enumerate() {
        let x = x + n as f32 * (half + 24.0);
        let mut y = y;
        ui.c.text(title, rect(x, y, half, 28.0), &Font::ui(13.0).weight(600), ink.soft(), Align::Left, VAlign::Middle);
        y += 32.0;
        let mine: Vec<usize> = (0..c.pods.len()).filter(|i| c.pods[*i].side == side).collect();
        let mut act: Option<(usize, u8)> = None;
        for (k, i) in mine.iter().enumerate() {
            let p = c.pods[*i].clone();
            let open = app.mods.pod.as_ref() == Some(&p.id);
            let b = rect(x, y, half, 44.0);
            let (a, h, _) = ui.pressable(ui::id(("pod", &p.id)), b);
            ui.c.fill(b, 11.0, ink.text.fade(0.05 + 0.04 * h + 0.03 * open as u8 as f32));
            let (glyph, name) = pod_kind(&p.kind);
            ui.c.icon(glyph, rect(b.x + 12.0, b.y, 20.0, b.h), 16.0, ink.accent);
            let label = p.title.clone().filter(|t| !t.is_empty()).unwrap_or(name.into());
            ui.c.text(&label, rect(b.x + 42.0, b.y, b.w - 150.0, b.h), &Font::ui(13.5), ink.text, Align::Left, VAlign::Middle);
            for (j, (g, tip)) in [("\u{E74A}", "Subir"), ("\u{E8AB}", "Al otro lado"), ("\u{E711}", "Quitar")].into_iter().enumerate() {
                let q = rect(b.right() - 98.0 + j as f32 * 31.0, b.cy() - 14.0, 28.0, 28.0);
                if j == 0 && k == 0 {
                    continue;
                }
                let r = ui.icon_button(ui::id(("pod act", &p.id, j)), q, g, 12.0, ink);
                crate::tip(ui, ui::id(("pod tip", &p.id, j)), q, r.hover, tip, ink);
                if r.clicked {
                    act = Some((*i, j as u8));
                }
            }
            if a.clicked {
                app.mods.pod = (!open).then(|| p.id.clone());
                app.mods.title.set(p.title.as_deref().unwrap_or(""));
                app.mods.find.set("");
            }
            y += 50.0;
            if open {
                y = pod(app, ui, rect(x + 12.0, y, half - 12.0, 0.0), &mut c.pods[*i], look) + 10.0;
            }
        }
        if mine.len() < EACH_SIDE {
            for (j, k) in ["apps", "music", "photo"].into_iter().enumerate() {
                let bw = (half - 12.0) / 3.0;
                let (glyph, name) = pod_kind(k);
                if ui.button(ui::id(("new pod", side, k)), rect(x + j as f32 * (bw + 6.0), y, bw, 32.0), name, glyph, Kind::Plain, ink) {
                    let id = format!("{:08x}", ui::id((velvet_shell::world::time().to_bits(), side, k)) as u32);
                    c.pods.push(Pod { id: id.clone(), side: side.into(), kind: k.into(), ..Default::default() });
                    app.mods.pod = Some(id);
                    app.mods.title.set("");
                    app.mods.find.set("");
                }
            }
            y += 40.0;
        }
        match act {
            Some((i, 0)) => {
                let before = mine[mine.iter().position(|m| *m == i).unwrap_or(1).max(1) - 1];
                c.pods.swap(before, i);
            }
            Some((i, 1)) => {
                let to = if side == "left" { "right" } else { "left" };
                if c.pods.iter().filter(|p| p.side == to).count() < EACH_SIDE {
                    c.pods[i].side = to.into();
                } else {
                    app.say(format!("Caben {EACH_SIDE} burbujas a cada lado"));
                }
            }
            Some((i, _)) => drop(c.pods.remove(i)),
            None => {}
        }
        low = low.max(y);
    }
    y = low;
    y + 10.0
}

fn pod(app: &mut App, ui: &mut Ui, r: Rect, p: &mut Pod, look: &Look) -> f32 {
    let ink = look.ink;
    let mut y = r.y;
    if p.kind == "whatsapp" {
        ui.c.text("Abre WhatsApp. Sus mensajes no se muestran en esta versión.", rect(r.x, y, r.w, 40.0), &Font::ui(12.5).wrap(), ink.soft(), Align::Left, VAlign::Top);
        return y + 40.0;
    }
    if p.kind != "photo" {
        let b = rect(r.x, y, r.w, 34.0);
        ui.c.fill(b, 9.0, ink.fill());
        if ui.field(ui::id("pod title"), b.pad(11.0, 0.0), &mut app.mods.title, "Nombre", &Font::ui(13.5), ink).changed {
            p.title = Some(app.mods.title.text.trim().to_owned()).filter(|t| !t.is_empty());
        }
        y += 42.0;
    }
    let id = p.id.clone();
    let change = |what: files::What, f: fn(&mut Pod, String)| {
        let id = id.clone();
        files::pick(what, false, move |v| {
            let Some(path) = v.into_iter().next() else { return };
            kit::later(move |app| {
                if let Some(p) = app.store.island.pods.iter_mut().find(|p| p.id == id) {
                    f(p, path.to_string_lossy().into_owned());
                }
                app.store.touch(SAVE_ISLAND);
            });
        });
    };
    match p.kind.as_str() {
        "music" => {
            let t = p.folder.clone().unwrap_or("Sin carpeta todavía".into());
            ui.c.text(&t, rect(r.x, y, r.w - 130.0, 32.0), &Font::ui(12.5), ink.soft(), Align::Left, VAlign::Middle);
            if ui.button(ui::id("pod folder"), rect(r.right() - 122.0, y, 122.0, 32.0), "Elegir carpeta", "", Kind::Plain, ink) {
                change(files::What::Folder, |p, f| p.folder = Some(f));
            }
            y += 38.0;
        }
        "photo" => {
            let img = p.photo.as_ref().filter(|f| !f.is_empty()).and_then(|f| apps::thumbnail(f, 320));
            let b = rect(r.x, y, 84.0, 84.0);
            kit::photo(ui, img.as_ref(), b, 12.0, "\u{E91B}", ink);
            if ui.button(ui::id("pod photo"), rect(b.right() + 14.0, y + 26.0, 116.0, 32.0), "Elegir foto", "", Kind::Plain, ink) {
                change(files::What::Pictures, |p, f| p.photo = Some(f));
            }
            y += 90.0;
        }
        _ => {
            let have: Vec<String> = p.apps.iter().map(|a| isle::target(&a.id)).collect();
            let (pick, used) = programs(ui, rect(r.x, y, r.w, 0.0), &have, &mut app.mods.find, Island::MAX_APPS, ink);
            match pick {
                Some(Pick::Out(i)) => drop(p.apps.remove(i)),
                Some(Pick::In(a)) => p.apps.push(PodApp { id: a.id, name: Some(a.name), icon: None }),
                None => {}
            }
            y += used;
        }
    }
    y
}

// ---------- Sets ----------

fn sets(app: &mut App, ui: &mut Ui, x: f32, y: f32, w: f32, look: &Look) -> f32 {
    let ink = look.ink;
    let gap = 18.0;
    let cols = if w > 640.0 { 2.0 } else { 1.0 };
    let tw = ((w - gap * (cols - 1.0)) / cols).floor();
    let h = (tw * 9.0 / 16.0).round();
    for (i, l) in LOOKS.iter().enumerate() {
        let b = rect(x + (i as f32 % cols) * (tw + gap), y + (i as f32 / cols).floor() * (h + 70.0), tw, h);
        if b.bottom() + 60.0 < 0.0 || b.y > ui.c.h {
            continue;
        }
        let (a, over, p) = ui.pressable(ui::id(("set", l.id)), b);
        let scene = velvet_core::library::Wallpaper::scene(l.scene, "");
        let wall: Option<Image> = app.library.thumb(ui, &scene);
        let img = app.mods.shots.get(ui, &format!("set {}", l.id), &What::Look(l), wall.as_ref().map(|w| (w, l.scene)), (tw, h), tw / 1536.0);
        ui.c.shadow(p, 15.0, 20.0 + 8.0 * over, 8.0, Color::BLACK.a(if look.dark() { 0.3 } else { 0.14 }));
        kit::photo(ui, img.as_ref(), p, 15.0, "\u{E790}", ink);
        ui.c.text(l.name, rect(b.x + 2.0, b.bottom() + 9.0, b.w - 90.0, 22.0), &Font::ui(14.5).weight(620), ink.text, Align::Left, VAlign::Middle);
        ui.c.text(l.about, rect(b.x + 2.0, b.bottom() + 30.0, b.w - 90.0, 20.0), &Font::ui(12.5), ink.soft(), Align::Left, VAlign::Middle);
        let go = ui.button(ui::id(("put", l.id)), rect(b.right() - 78.0, b.bottom() + 12.0, 78.0, 32.0), "Poner", "", Kind::Primary, ink);
        if go || a.clicked {
            put(app, l);
        }
    }
    y + (LOOKS.len() as f32 / cols).ceil() * (h + 70.0)
}

/// The widgets of a set, ready for the desktop.
pub fn widgets_of(l: &velvet_core::mods::Look) -> Vec<Placed> {
    l.widgets
        .iter()
        .enumerate()
        .map(|(i, (id, x, y, scale, accent))| {
            let mut p = Placed { uid: i as u64 + 1, id: id.to_string(), x: *x, y: *y, scale: *scale, ..Default::default() };
            if !accent.is_empty() {
                p.options.insert("accent".into(), accent.to_string());
            }
            p
        })
        .collect()
}

fn put(app: &mut App, l: &'static velvet_core::mods::Look) {
    let was = Before { mods: app.store.mods.clone(), island: app.store.island.clone(), widgets: app.store.widgets.clone(), wallpaper: app.store.wallpaper() };
    let b = preview::bar_of(l);
    app.store.change(TASKBAR, |m| {
        (m.is_enabled, m.selected_theme, m.bar_color, m.taskbar_edge, m.taskbar_align, m.bar_opacity) = (true, b.selected_theme, b.bar_color, b.taskbar_edge, b.taskbar_align, b.bar_opacity);
        m.bar_accent.clear();
    });
    for (id, theme) in [(START, l.menus.0), (CONTROL, l.menus.1)] {
        app.store.change(id, |m| {
            m.dress(theme);
            m.is_enabled = true;
        });
    }
    for d in [DESKTOP, GLASSOS] {
        app.store.change(d, |m| m.is_enabled = false);
    }
    (app.store.island.enabled, app.store.island.theme) = (true, l.island.into());
    app.store.touch(SAVE_ISLAND | MODS);
    app.store.set_widgets(widgets_of(l));
    crate::library::put_scene(app, l.scene);
    app.offer(
        format!("{} está en tu escritorio", l.name),
        Some(("Deshacer".into(), Box::new(move |app: &mut App| {
            (app.store.mods, app.store.island) = (was.mods, was.island);
            app.store.touch(SAVE_ISLAND | MODS);
            app.store.set_widgets(was.widgets);
            app.store.show(&was.wallpaper, "", None);
        }))),
    );
}
