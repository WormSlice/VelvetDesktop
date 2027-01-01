//! Desktop widgets. None of them lives in a box: letters, objects and drawings right on the wallpaper.
use crate::Data;
use velvet_core::widgets::Placed;
use velvet_gfx::{Align, Color, Font, Image, Rect, Response, Ui, VAlign, rect, ui};

mod life;
mod sound;
mod time;
pub use life::{bin, weather_icon};
pub use time::time_words;

/// What the person did on a widget, for the desktop to carry out.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    /// Keeps one of its options.
    Set(&'static str, String),
    PlayPause,
    Next,
    Previous,
    /// A program, file or address.
    Open(String),
    Search,
    Lock,
    Sleep,
    Restart,
    Off,
    Bin,
    /// Opens the editor of this widget.
    Edit,
}

/// What it reads from the world: nothing is measured or repainted for more than this.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Need {
    Music,
    Bands,
    Pc,
    Weather,
    Battery,
    Bin,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Field {
    Text,
    /// Several lines.
    Long,
    /// "2026-12-31"
    Date,
    /// Files, one per line, at most this many.
    Photos(usize),
    /// Programs, one per line.
    Apps,
    /// Whether it is on by default.
    Switch(bool),
    Choice(&'static [&'static str]),
    Number(i32, i32, i32),
}

pub struct Opt {
    pub key: &'static str,
    pub name: &'static str,
    pub field: Field,
}

const fn opt(key: &'static str, name: &'static str, field: Field) -> Opt {
    Opt { key, name, field }
}

pub struct Design {
    pub id: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    /// Logical pixels at its natural scale.
    pub size: (f32, f32),
    pub accent: u32,
    pub needs: &'static [Need],
    pub opts: &'static [Opt],
    /// Whether letters and lines throw a soft shadow, to read over any picture.
    pub shadow: bool,
    pub paint: fn(&mut Cx),
}

pub const GROUPS: [&str; 7] = ["Relojes", "Fechas", "Música", "Tiempo", "Fotos y dibujos", "Notas y metas", "Tu PC"];

pub struct Cx<'a> {
    pub ui: &'a mut Ui,
    pub d: &'a Data,
    pub p: &'a Placed,
    pub w: f32,
    pub h: f32,
    pub ink: Color,
    pub accent: Color,
    pub acts: Vec<Act>,
    /// Pictures and program icons by path and size (0 = icon); None while they load.
    pub picture: &'a dyn Fn(&str, u32) -> Option<Image>,
    /// Where the pointer is, seen from the centre of the widget, in its own size.
    pub look: (f32, f32),
}

impl Cx<'_> {
    pub fn text(&self, s: &str, x: f32, y: f32, f: &Font, color: Color, a: Align) {
        self.ui.c.label(s, x, y, f, color, a);
    }
    pub fn put(&self, s: &str, r: Rect, f: &Font, color: Color, a: Align) {
        self.ui.c.text(s, r, f, color, a, VAlign::Middle);
    }
    fn area(&mut self, name: &str, r: Rect) -> Response {
        self.ui.area(ui::id(("w", name)), r)
    }
    pub fn opt(&self, key: &str) -> &str {
        self.p.opt(key)
    }
    pub fn on(&self, key: &str, default: bool) -> bool {
        match self.opt(key) {
            "" => default,
            v => v == "si",
        }
    }
    pub fn num(&self, key: &str, default: i32) -> i32 {
        self.opt(key).parse().unwrap_or(default)
    }
    /// Its text, or what the design says while the person has not written one.
    pub fn say<'b>(&'b self, key: &str, default: &'b str) -> &'b str {
        match self.opt(key) {
            "" => default,
            v => v,
        }
    }
    pub fn hour(&self) -> u32 {
        let h = self.d.now.hour;
        if self.on("h24", true) { h } else { (h + 11) % 12 + 1 }
    }
    pub fn clock_text(&self) -> String {
        format!("{}:{:02}", self.hour(), self.d.now.minute)
    }
    /// The font of the design, or the family the person prefers.
    pub fn face(&self, f: Font) -> Font {
        match self.opt("font") {
            "Moderna" => Font { family: "Segoe UI Variable Display", ..f },
            "Condensada" => Font { family: "Bahnschrift", stretch: 3, ..f },
            "Clásica" => Font { family: "Sitka Display", ..f },
            "A mano" => Font { family: "Ink Free", ..f },
            "Máquina" => Font { family: "Cascadia Mono", ..f },
            _ => f,
        }
    }
    /// The same font, smaller if the text does not fit in that width.
    pub fn fit(&self, s: &str, f: Font, w: f32) -> Font {
        let have = self.ui.c.measure(s, &f, 1e5).0;
        if have > w { f.size(f.size * w / have) } else { f }
    }
    /// Paints again after some seconds.
    pub fn after(&mut self, s: f32) {
        self.ui.after(s);
    }
    pub fn next_second(&mut self) {
        self.ui.after(1.005 - self.d.now.ms as f32 / 1000.0);
    }
    pub fn next_minute(&mut self) {
        self.ui.after(60.02 - self.d.now.second as f32 - self.d.now.ms as f32 / 1000.0);
    }
    pub fn all(&self) -> Rect {
        rect(0.0, 0.0, self.w, self.h)
    }
}

const FONT: Opt = opt("font", "Letra", Field::Choice(&["Del diseño", "Moderna", "Condensada", "Clásica", "A mano", "Máquina"]));
const H24: Opt = opt("h24", "Formato de 24 horas", Field::Switch(true));
const SECONDS: Opt = opt("seconds", "Segundos", Field::Switch(true));

const BASE: Design = Design { id: "", name: "", group: "", size: (300.0, 200.0), accent: 0xFF6A45, needs: &[], opts: &[], shadow: true, paint: |_| () };

macro_rules! designs {
    ($($group:literal { $($id:literal $name:literal ($w:literal, $h:literal) $paint:path $({ $($k:ident: $v:expr),* $(,)? })?;)* })*) => {
        pub const DESIGNS: &[Design] = &[$($(Design { id: $id, name: $name, group: $group, size: ($w as f32, $h as f32), paint: $paint, $($($k: $v,)*)? ..BASE },)*)*];
    };
}

designs! {
    "Relojes" {
        "clock.tower" "Torre" (250, 390) time::tower { opts: &[H24, FONT] };
        "clock.thin" "Filo" (520, 220) time::thin { opts: &[H24, FONT] };
        "clock.outline" "Contorno" (560, 230) time::outline { opts: &[H24, FONT], accent: 0xFFB340 };
        "clock.words" "En palabras" (460, 250) time::words { opts: &[FONT] };
        "clock.hands" "Agujas" (300, 300) time::hands { opts: &[SECONDS] };
        "clock.orbit" "Órbitas" (300, 300) time::orbit { opts: &[H24], accent: 0x6AA7FF };
        "clock.dots" "Puntos" (520, 150) time::dots { opts: &[H24], accent: 0xFF453A };
        "clock.flip" "Solapas" (440, 220) time::flip { opts: &[H24], shadow: false };
        "clock.ring" "Sello" (320, 320) time::ring { opts: &[H24, FONT] };
    }
    "Fechas" {
        "date.spaced" "Espaciado" (700, 190) time::spaced { opts: &[H24, FONT] };
        "date.poster" "Cartel" (380, 330) time::poster;
        "date.script" "Manuscrita" (520, 230) time::script;
        "date.tategaki" "Tategaki" (210, 440) time::tategaki { accent: 0xD23B2E };
        "date.month" "Mes" (310, 300) time::month { opts: &[FONT] };
        "date.week" "Semana" (480, 100) time::week { opts: &[FONT] };
        "date.year" "Año en puntos" (470, 230) time::year_dots;
        "date.progress" "Lo que va" (360, 230) time::progress;
        "date.countdown" "Faltan" (380, 230) time::countdown { opts: &[opt("title", "Para qué", Field::Text), opt("date", "Fecha", Field::Date), FONT] };
        "date.moon" "Luna" (260, 320) time::moon { shadow: false };
    }
    "Música" {
        "music.vinyl" "Vinilo" (560, 280) sound::vinyl { needs: &[Need::Music], shadow: false };
        "music.cover" "Portada" (320, 400) sound::cover { needs: &[Need::Music], shadow: false };
        "music.title" "Título" (600, 230) sound::title { needs: &[Need::Music], opts: &[FONT] };
        "music.cassette" "Casete" (380, 250) sound::cassette { needs: &[Need::Music], shadow: false };
        "music.bars" "Barras" (900, 170) sound::bars { needs: &[Need::Bands], shadow: false };
        "music.wave" "Ondas" (900, 200) sound::wave { needs: &[Need::Bands], shadow: false, accent: 0x6AA7FF };
        "music.ring" "Aro" (360, 360) sound::ring { needs: &[Need::Bands, Need::Music], shadow: false };
    }
    "Tiempo" {
        "weather.big" "Temperatura" (380, 230) life::temperature { needs: &[Need::Weather], opts: &[FONT] };
        "weather.sky" "Cielo" (360, 240) life::sky { needs: &[Need::Weather], shadow: false };
        "weather.days" "Próximos días" (460, 220) life::days { needs: &[Need::Weather], accent: 0xFFB340 };
        "weather.hours" "Por horas" (560, 190) life::hours { needs: &[Need::Weather], accent: 0xFFB340 };
        "weather.sun" "Camino del sol" (420, 210) life::sun { needs: &[Need::Weather], accent: 0xFFB340 };
    }
    "Fotos y dibujos" {
        "photo.polaroid" "Polaroid" (300, 350) life::polaroid { opts: &[opt("photos", "Foto", Field::Photos(1)), opt("text", "Texto", Field::Text)], shadow: false };
        "photo.strip" "Fotomatón" (190, 500) life::strip { opts: &[opt("photos", "Fotos", Field::Photos(3))], shadow: false };
        "photo.shape" "Recorte" (300, 380) life::shape { opts: &[opt("photos", "Foto", Field::Photos(1)), opt("shape", "Forma", Field::Choice(&["Arco", "Flor", "Piedra", "Círculo"]))], shadow: false };
        "art.cat" "Gato" (240, 250) life::cat { shadow: false, accent: 0xF7C948 };
        "art.plant" "Planta" (240, 330) life::plant { shadow: false, accent: 0xE8734A };
        "art.stars" "Constelación" (400, 300) life::stars { opts: &[opt("sign", "Signo", Field::Choice(&["El de hoy", "Aries", "Tauro", "Géminis", "Cáncer", "Leo", "Virgo", "Libra", "Escorpio", "Sagitario", "Capricornio", "Acuario", "Piscis"]))], accent: 0xFFE9B8 };
    }
    "Notas y metas" {
        "note.paper" "Nota" (290, 290) life::paper { opts: &[opt("text", "Texto", Field::Long)], shadow: false, accent: 0xFFE082 };
        "note.todo" "Pendientes" (340, 330) life::todo { opts: &[opt("title", "Título", Field::Text), opt("items", "Cosas, una por línea", Field::Long)] };
        "note.quote" "Frase" (520, 230) life::quote { opts: &[opt("text", "Tu frase", Field::Long), opt("author", "De quién", Field::Text), FONT] };
        "note.habit" "Constancia" (360, 210) life::habit { opts: &[opt("title", "Qué", Field::Text)], accent: 0x5ED39A };
        "note.focus" "Concentración" (280, 280) life::focus { opts: &[opt("minutes", "Minutos", Field::Number(5, 120, 25))] };
        "note.hello" "Saludo" (640, 200) life::hello { opts: &[opt("name", "Tu nombre", Field::Text), FONT] };
        "note.water" "Agua" (420, 130) life::water { opts: &[opt("goal", "Vasos al día", Field::Number(4, 12, 8))], accent: 0x4FC3F7 };
    }
    "Tu PC" {
        "pc.lines" "Estado" (360, 200) life::lines { needs: &[Need::Pc] };
        "pc.graph" "Pulso" (420, 190) life::graph { needs: &[Need::Pc] };
        "pc.battery" "Batería" (320, 170) life::battery { needs: &[Need::Battery], accent: 0x5ED39A };
        "pc.net" "Red" (320, 130) life::net { needs: &[Need::Pc] };
        "pc.power" "Energía" (300, 80) life::power;
        "pc.apps" "Accesos" (440, 110) life::launcher { opts: &[opt("apps", "Programas", Field::Apps)], shadow: false };
        "pc.search" "Buscar" (460, 80) life::search { opts: &[opt("text", "Texto", Field::Text)] };
        "pc.bin" "Papelera" (150, 180) life::bin_widget { needs: &[Need::Bin], shadow: false };
    }
}

pub fn find(id: &str) -> Option<&'static Design> {
    DESIGNS.iter().find(|d| d.id == id)
}

/// How it looks in the gallery, where the person has not filled anything in yet.
pub fn sample(d: &Design, data: &Data) -> Placed {
    let today = data.now.epoch_day();
    let set = |v: &[(&str, String)]| v.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
    let options = match d.id {
        "note.habit" => set(&[("days", (1..80).filter(|i| i % 9 != 7 && i % 11 != 4 || *i < 6).chain([0]).map(|i| (today - i).to_string()).collect::<Vec<_>>().join(" "))]),
        "note.water" => set(&[("had", format!("{today} 5"))]),
        "note.quote" => set(&[("text", "El camino se hace andando".into())]),
        "date.countdown" => set(&[("title", "el viaje".into()), ("date", { let y = data.now.year + 1; format!("{y}-02-12") })]),
        _ => Default::default(),
    };
    Placed { id: d.id.into(), options, ..Default::default() }
}

/// Paints a widget at its natural size. `behind` is how bright the wallpaper is there, 0..1.
pub fn paint(d: &Design, ui: &mut Ui, data: &Data, p: &Placed, behind: f32, look: (f32, f32), picture: &dyn Fn(&str, u32) -> Option<Image>) -> Vec<Act> {
    let ink = Color::parse(&p.color).unwrap_or(if behind > 0.62 { Color::hex(0x15161A) } else { Color::WHITE });
    let mut accent = Color::parse(p.opt("accent")).unwrap_or(Color::hex(d.accent));
    if d.shadow {
        // A colour as bright as the wallpaper would be lost on it.
        accent = accent.mix(ink, (1.0 - (accent.luma() - behind).abs() / 0.26).clamp(0.0, 1.0) * 0.62);
    }
    let shadow = d.shadow && p.opt("shadow") != "no";
    if shadow {
        ui.c.shadow_begin();
    }
    let dark = ink.luma() > 0.5;
    let mut cx = Cx { ui, d: data, p, w: d.size.0, h: d.size.1, ink, accent, acts: vec![], picture, look };
    (d.paint)(&mut cx);
    let acts = cx.acts;
    if shadow {
        // Under dark letters a light halo; under light ones a dark one.
        ui.c.shadow_end(7.0, 1.5, if dark { Color::BLACK.a(0.55) } else { Color::WHITE.a(0.65) });
    }
    acts
}

/// The design that takes the place of one of 1.x.
pub fn from_old(id: &str) -> Option<&'static str> {
    let id = id.trim_start_matches("wallpaperly.widget.").trim_start_matches("x-").trim_start_matches("ios.");
    const MAP: &[(&str, &str)] = &[
        ("clock.thin", "clock minimal hyprlock lcdclock neonclock"),
        ("clock.tower", "blocks condensed geovert pills"),
        ("clock.words", "timewords wordgrid"),
        ("clock.hands", "analog romanclock daynight24"),
        ("clock.orbit", "rings ricegauges"),
        ("clock.dots", "dotmatrix pixelclock binaryclock nixie arcade hearts retromon"),
        ("clock.flip", "flipclock tearoff"),
        ("clock.ring", "textring worldclock tzplanner"),
        ("date.spaced", "spacedday geoday monoline"),
        ("date.poster", "magazine dateblock outlineday mangapanel"),
        ("date.script", "handwrite lovelyday serifweek todayis bilingual"),
        ("date.tategaki", "tategaki animesky sakura"),
        ("date.month", "monthcal aesthmonth pastelday"),
        ("date.week", "weekstrip dayruler weeknum weekend dayplan schedule"),
        ("date.year", "yeardots yearmini seasons"),
        ("date.progress", "yearprogress workday agecounter"),
        ("date.countdown", "countdown deadline birthdays alarm meeting"),
        ("date.moon", "moonphase"),
        ("music.vinyl", "vinyl riceplayer musicring radio"),
        ("music.cover", "musiccard coverbig mediapill"),
        ("music.title", "nowplaying musicmini marquee"),
        ("music.cassette", "cassette"),
        ("music.bars", "topviz dualbar"),
        ("music.wave", "waveform ambient"),
        ("music.ring", "radialviz"),
        ("weather.big", "calmweather weatherorb feelslike wind uv airquality"),
        ("weather.sky", "weatherhero umbrella"),
        ("weather.days", "forecast weekbars"),
        ("weather.hours", "rainhours temphours"),
        ("weather.sun", "suntimes goldenhour"),
        ("art.cat", "nekoclock"),
        ("note.paper", "papercard stickynote reminders intention"),
        ("note.todo", "todo kanban matrix routine goals meds subs"),
        ("note.quote", "quote wordday"),
        ("note.habit", "habits streak mood reading"),
        ("note.focus", "pomodoro timer stopwatch metronome breathe eyerest activebreak fasting"),
        ("note.hello", "greeting geogreet riceprofile"),
        ("note.water", "water"),
        ("pc.lines", "neofetch ramgraph diskspace mypc ramtiles pchealth statusbar uptime"),
        ("pc.graph", "cpugraph speedo"),
        ("pc.battery", "batterypro batterylog"),
        ("pc.net", "netspeed ping"),
        ("pc.power", "ricepower powermini"),
        ("pc.apps", "appfolder quicklinks launcher places aitools winsettings"),
        ("pc.search", "websearch translate"),
        ("pc.bin", "recyclebin"),
    ];
    MAP.iter().find(|m| m.1.split(' ').any(|o| o == id)).map(|m| m.0)
}

#[test]
fn every_design_is_known_once() {
    for (i, d) in DESIGNS.iter().enumerate() {
        assert!(GROUPS.contains(&d.group), "{}", d.id);
        assert!(!DESIGNS[..i].iter().any(|o| o.id == d.id || o.name == d.name), "{}", d.id);
    }
    assert_eq!(from_old("wallpaperly.widget.quote"), Some("note.quote"));
    assert_eq!(from_old("wallpaperly.widget.ios.appfolder"), Some("pc.apps"));
    assert_eq!(from_old("wallpaperly.widget.x-crypto"), None);
}
