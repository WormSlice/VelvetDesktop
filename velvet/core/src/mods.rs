use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub const FILE: &str = "desktop_mods.json";

pub const TASKBAR: &str = "wallpaperly.mod.taskbar.styler";
pub const START: &str = "wallpaperly.mod.startmenu.styler";
pub const CONTROL: &str = "wallpaperly.mod.controlcenter";
pub const GLASSOS: &str = "wallpaperly.mod.macos.tahoe";
pub const DESKTOP: &str = "wallpaperly.mod.desktop";
pub const EXPLORER: &str = "wallpaperly.mod.explorer.backdrop";
pub const GUIDE: &str = "wallpaperly.mod.shortcut.guide";
pub const ON_TOP: &str = "wallpaperly.mod.alwaysontop";
pub const AWAKE: &str = "wallpaperly.mod.keepawake";
pub const SCREENFX: &str = "wallpaperly.mod.screenfx";
pub const SET: &str = "wallpaperly.set.";

/// What the user chose for one mod. Name, text and templates live in the catalogue, not in the file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Mod {
    pub id: String,
    pub is_enabled: bool,
    pub selected_theme: Option<String>,
    pub glass_blur: i32,
    /// auto, bottom, top, left, right.
    pub taskbar_edge: String,
    /// center, start, end.
    pub taskbar_align: String,
    pub tray_at_start: Option<bool>,
    pub show_top_bar: Option<bool>,
    pub dock_icon_size: f64,
    pub dock_magnify: Option<bool>,
    pub desk_accent: String,
    pub apply_theme_wallpaper: Option<bool>,
    pub sync_windows_theme: Option<bool>,
    pub minimize_to_dock: Option<bool>,
    pub disabled_parts: Vec<String>,

    // New in 2.0.
    /// Bar colour, "#RRGGBB"; empty = the template's own.
    pub bar_color: String,
    /// 0..100.
    pub bar_opacity: i32,
    /// Logical pixels; 0 = the Windows taskbar's height.
    pub bar_size: i32,
    pub bar_radius: i32,
    pub show_labels: bool,
    pub show_seconds: bool,
    pub autohide: bool,
    pub all_monitors: bool,
    /// Accent of the running mark; empty = the Windows accent.
    pub bar_accent: String,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

impl Default for Mod {
    fn default() -> Self {
        Mod {
            id: String::new(),
            is_enabled: false,
            selected_theme: None,
            glass_blur: 50,
            taskbar_edge: "auto".into(),
            taskbar_align: "center".into(),
            tray_at_start: Some(false),
            show_top_bar: Some(true),
            dock_icon_size: 48.0,
            dock_magnify: Some(true),
            desk_accent: "Del tema".into(),
            apply_theme_wallpaper: Some(true),
            sync_windows_theme: Some(true),
            minimize_to_dock: Some(false),
            disabled_parts: vec![],
            bar_color: String::new(),
            bar_opacity: 90,
            bar_size: 0,
            bar_radius: 14,
            show_labels: false,
            show_seconds: false,
            autohide: false,
            all_monitors: false,
            bar_accent: String::new(),
            rest: Map::new(),
        }
    }
}

impl Mod {
    pub fn theme(&self) -> &str {
        self.selected_theme.as_deref().unwrap_or("")
    }
}

/// One entry of the catalogue.
pub struct Info {
    pub id: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    pub about: &'static str,
    pub glyph: &'static str,
    pub themes: &'static [&'static str],
    pub on: bool,
    /// Only one full interface can be on at a time.
    pub exclusive: bool,
}

const fn info(id: &'static str, name: &'static str, group: &'static str, glyph: &'static str, themes: &'static [&'static str], about: &'static str) -> Info {
    Info { id, name, group, about, glyph, themes, on: false, exclusive: false }
}

pub const TASKBAR_THEMES: &[&str] = &["Lisa", "Cristal", "Transparente", "Isla", "Tres islas", "Cápsulas", "Línea", "Relieve"];
pub const START_THEMES: &[&str] = &["Liquid Glass", "Una hoja", "Lado a lado", "Solo búsqueda", "Columna", "Mosaico"];
pub const CONTROL_THEMES: &[&str] =
    &["Liquid Glass", "Estilo macOS", "Estilo GNOME", "Estilo KDE", "Estilo Android", "Estilo Galaxy", "Estilo iPhone", "Mosaico", "Liquid Glass Burbujas", "Velvet", "Grafito", "Sencillo Oscuro", "Sencillo Claro", "Lista Compacta", "Panel Lateral"];
pub const EXPLORER_TONES: &[&str] = &["Negro", "Grafito", "Azul noche", "Morado", "Vino"];
pub const PALETTES: &[&str] = &["Negro", "Grafito", "Medianoche", "Aurora", "Océano", "Bosque", "Atardecer", "Blanco"];

/// Accents of Escritorio Velvet.
pub const ACCENTS: &[(&str, &str)] = &[
    ("Del tema", ""), ("Coral", "#FF6A45"), ("Malva", "#B79CFF"), ("Rosa", "#FF8FB3"), ("Rojo", "#FF5F6D"), ("Melocotón", "#FFA26B"),
    ("Amarillo", "#F7C948"), ("Verde", "#5ED39A"), ("Turquesa", "#4FD1C5"), ("Azul", "#6AA7FF"),
];

pub const CATALOG: &[Info] = &[
    Info {
        on: true,
        ..info(TASKBAR, "Barra de tareas", "Sistema", "\u{E90E}", TASKBAR_THEMES,
            "Sustituye la barra de Windows por la de Velvet. Elige el diseño, el color, el borde de la pantalla y qué se muestra.")
    },
    Info {
        on: true,
        ..info(START, "Menú de inicio", "Sistema", "\u{E8A9}", START_THEMES,
            "Menú propio con buscador, apps ancladas y archivos recientes. Se abre con la tecla Windows y el botón de inicio.")
    },
    info(CONTROL, "Centro de control", "Sistema", "\u{E9E9}", CONTROL_THEMES,
        "Wi-Fi, Bluetooth, brillo, volumen, música y accesos rápidos en un solo panel. Sustituye al de Windows (Win+A)."),
    Info {
        exclusive: true,
        ..info(DESKTOP, "Escritorio Velvet", "Interfaz completa", "\u{E7F4}", PALETTES,
            "Barra superior con tus escritorios y el reloj, un dock que sube desde abajo y un lanzador propio.")
    },
    Info {
        exclusive: true,
        ..info(GLASSOS, "GlassOS", "Interfaz completa", "\u{E950}", &["GlassOS Claro", "GlassOS Oscuro"],
            "Todo el escritorio en cristal: barra superior, dock con aumento, cuadrícula de apps y búsqueda rápida con Alt+Espacio.")
    },
    info(EXPLORER, "Explorador translúcido", "Ventanas", "\u{E8B7}", EXPLORER_TONES,
        "El Explorador de archivos se vuelve de cristal, con el tono y la transparencia que elijas."),
    info(SCREENFX, "Animaciones de pantalla", "Ventanas", "\u{E945}", &["Ctrl+Shift+1, 2 y 3", "Ctrl+Shift+F1, F2 y F3"],
        "Un corte de espada, un agujero negro o una lluvia de cenizas que deshacen la pantalla entera y la devuelven."),
    info(ON_TOP, "Siempre visible", "Ventanas", "\u{E718}", &[],
        "Win+Ctrl+T fija la ventana activa por encima de las demás. Otra vez para soltarla."),
    info(GUIDE, "Guía de atajos", "Ayuda", "\u{E765}", &[],
        "Mantén pulsada la tecla Windows y aparecen los atajos más útiles."),
    info(AWAKE, "Mantener encendido", "Ayuda", "\u{EC4A}", &["Sistema y pantalla", "Solo el sistema"],
        "El PC no se suspende mientras está activo."),
];

/// A look for the whole desktop: bar, island, widgets and wallpaper that go together.
pub struct Look {
    pub id: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    /// Taskbar design and its colour.
    pub bar: &'static str,
    pub color: &'static str,
    pub edge: &'static str,
    pub align: &'static str,
    pub island: &'static str,
    pub scene: &'static str,
    /// Design, place on the screen (0..1), size and accent.
    pub widgets: &'static [(&'static str, f32, f32, f32, &'static str)],
}

pub const LOOKS: &[Look] = &[
    Look {
        id: "noche",
        name: "Noche clara",
        about: "Todo en negro sobre un cielo con estrellas",
        bar: "Isla",
        color: "#0B0B0E",
        edge: "bottom",
        align: "center",
        island: "negro",
        scene: "stars",
        widgets: &[("clock.thin", 0.24, 0.24, 1.0, ""), ("date.moon", 0.84, 0.32, 0.9, ""), ("note.quote", 0.24, 0.72, 0.8, "")],
    },
    Look {
        id: "sakura",
        name: "Sakura",
        about: "Rosa y tinta, con la fecha en vertical",
        bar: "Cápsulas",
        color: "#3A1B2C",
        edge: "bottom",
        align: "center",
        island: "rosa",
        scene: "sakura",
        widgets: &[("date.tategaki", 0.10, 0.42, 1.1, "#FF7EB6"), ("clock.ring", 0.84, 0.30, 0.9, "#FF7EB6"), ("art.cat", 0.84, 0.76, 0.8, "")],
    },
    Look {
        id: "oceano",
        name: "Profundidad",
        about: "Azules fríos, la barra a un lado y la música al centro",
        bar: "Isla",
        color: "#0A2F45",
        edge: "left",
        align: "center",
        island: "oceano",
        scene: "jelly",
        widgets: &[("clock.outline", 0.52, 0.27, 1.1, "#4FC3F7"), ("music.wave", 0.53, 0.76, 0.9, "#4FC3F7")],
    },
    Look {
        id: "bosque",
        name: "Bosque",
        about: "Verdes tranquilos, el tiempo y una planta",
        bar: "Tres islas",
        color: "#14261B",
        edge: "bottom",
        align: "center",
        island: "bosque",
        scene: "forest",
        widgets: &[("weather.big", 0.17, 0.26, 1.1, "#5ED39A"), ("date.week", 0.50, 0.16, 1.0, "#5ED39A"), ("art.plant", 0.88, 0.70, 0.9, "")],
    },
    Look {
        id: "atardecer",
        name: "Última luz",
        about: "Arena y naranja, con números grandes",
        bar: "Lisa",
        color: "#2A1512",
        edge: "bottom",
        align: "start",
        island: "atardecer",
        scene: "dunes",
        widgets: &[("clock.tower", 0.12, 0.40, 1.1, "#FF8A4C"), ("weather.sun", 0.82, 0.22, 1.0, "#FFB340")],
    },
    Look {
        id: "arcade",
        name: "Arcade",
        about: "Neón, puntos de luz y casete",
        bar: "Línea",
        color: "#120A24",
        edge: "bottom",
        align: "center",
        island: "aurora",
        scene: "arcade",
        widgets: &[("clock.dots", 0.50, 0.17, 1.1, "#FF4FA3"), ("music.cassette", 0.13, 0.70, 0.9, ""), ("pc.graph", 0.85, 0.72, 0.9, "#4FC3F7")],
    },
    Look {
        id: "dia",
        name: "Día blanco",
        about: "Claro y aireado, para trabajar",
        bar: "Isla",
        color: "#F4F4F6",
        edge: "bottom",
        align: "center",
        island: "blanco",
        scene: "summer",
        widgets: &[("date.spaced", 0.50, 0.22, 1.0, ""), ("note.todo", 0.86, 0.55, 0.9, "#FF6A45"), ("date.month", 0.13, 0.62, 0.9, "#FF6A45")],
    },
    Look {
        id: "papel",
        name: "Papel",
        about: "Recortes de colores, notas y fotos",
        bar: "Relieve",
        color: "#3B2A4A",
        edge: "bottom",
        align: "center",
        island: "grafito",
        scene: "paper",
        widgets: &[("note.paper", 0.12, 0.32, 0.9, ""), ("photo.polaroid", 0.88, 0.34, 0.9, ""), ("clock.words", 0.50, 0.25, 0.95, "#FFB340")],
    },
];

pub fn info_of(id: &str) -> Option<&'static Info> {
    CATALOG.iter().find(|i| i.id == id)
}

/// The taskbar templates of 1.x and what replaces them.
fn migrate_theme(t: &str) -> Option<&'static str> {
    Some(match t {
        "SimpleTransparent" | "Liquid Glass" => "Cristal",
        "Translucent" => "Transparente",
        "Simple taskbar" => "Lisa",
        "Liquid Glass Ajustado" | "Simple Ajustado" => "Isla",
        "Píldora Flotante" => "Cápsulas",
        "Islas Separadas" => "Tres islas",
        _ => return None,
    })
}

/// The user's mods, always one per catalogue entry.
pub fn load() -> Vec<Mod> {
    complete(crate::load(FILE))
}

fn complete(mut have: Vec<Mod>) -> Vec<Mod> {
    for i in CATALOG {
        let first = i.themes.first().map(|s| s.to_string());
        match have.iter_mut().find(|m| m.id == i.id) {
            None => have.push(Mod { id: i.id.into(), is_enabled: i.on, selected_theme: first, ..Default::default() }),
            Some(m) => {
                if m.id == TASKBAR
                    && let Some(t) = migrate_theme(m.theme())
                {
                    m.selected_theme = Some(t.into());
                }
                // "Grafito, medio transparente" held two choices in one name.
                if m.id == EXPLORER
                    && let Some((tone, how)) = m.theme().to_owned().split_once(", ")
                {
                    m.glass_blur = if how.starts_with("poco") { 25 } else if how.starts_with("muy") { 75 } else { 50 };
                    m.selected_theme = Some(tone.to_owned());
                }
                if !i.themes.is_empty() && !i.themes.contains(&m.theme()) {
                    m.selected_theme = first;
                }
            }
        }
    }
    have
}

pub fn save(mods: &[Mod]) {
    let _ = crate::save(FILE, &mods);
}

#[test]
fn old_mods_survive() {
    let old: Vec<Mod> = serde_json::from_str(
        r#"[{"Id":"wallpaperly.mod.taskbar.styler","Name":"x","IsEnabled":true,"SelectedTheme":"Liquid Glass Ajustado","GlassBlur":48,"TaskbarAlign":"start"},
            {"Id":"wallpaperly.mod.explorer.backdrop","IsEnabled":true,"SelectedTheme":"Vino, muy transparente"}]"#,
    )
    .unwrap();
    let m = complete(old);
    let bar = m.iter().find(|m| m.id == TASKBAR).unwrap();
    assert_eq!((bar.theme(), bar.glass_blur, bar.taskbar_align.as_str(), bar.is_enabled), ("Isla", 48, "start", true));
    let ex = m.iter().find(|m| m.id == EXPLORER).unwrap();
    assert_eq!((ex.theme(), ex.glass_blur), ("Vino", 75));
    assert_eq!(m.len(), CATALOG.len());
}
