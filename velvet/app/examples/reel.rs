//! VELVET_DATA=... reel.exe <times.txt> <wallpapers.txt> <out.mp4 | folder> [from to]   The vertical film (silent: its times come
//! from the narration) or, with a folder, the posters; the pictures of the README if the folder is called readme. Every piece is the real one, over frames of the wallpapers given.
//! What has to be read stays away from the edges, where the apps of phones put their buttons and cut the picture.
use std::collections::HashMap;
use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};
use std::rc::Rc;
use velvet_art::widgets as art;
use velvet_core::island::Island;
use velvet_core::mods::{CONTROL, DESKTOP, GLASSOS, Mod, START, TASKBAR};
use velvet_core::widgets::Placed;
use velvet_gfx::image::Pixels;
use velvet_gfx::ui::{Button, Event};
use velvet_gfx::*;
use velvet_shell::control::{self, Control};
use velvet_shell::extra::deskmenu;
use velvet_shell::find::Hit;
use velvet_shell::island::{Osd, State, Toast, View_};
use velvet_shell::popup::{self, Cards, Entry, Menu, Panel};
use velvet_shell::skin::Skin;
use velvet_shell::start::{self, Start};
use velvet_shell::world::{self, Topic};
use velvet_shell::{apps, desk, gpu, looks, set_gpu, sys};

const FPS: f32 = 30.0;
const W: f32 = 1080.0;
const H: f32 = 1920.0;
/// Where the pieces go, under the words.
const CARD: Rect = rect(130.0, 470.0, 800.0, 880.0);
const DISPLAY: Font = Font::new("Segoe UI Variable Display", 66.0, 650).lead(1.14).track(-14.0).wrap();

// ---------- Wallpapers ----------

struct Source {
    path: String,
    seek: f32,
    focus: f32,
}

/// Frames of a wallpaper, taken from ffmpeg one by one.
struct Feed {
    child: Child,
    w: u32,
    h: u32,
    last: Option<Image>,
}

impl Feed {
    fn new(s: &Source, wide: bool) -> Feed {
        let (w, h) = if wide { (1920, 1080) } else { (1680, 1920) };
        let f = format!("scale={w}:{h}:force_original_aspect_ratio=increase:flags=lanczos,crop={w}:{h}:(iw-{w})*{}:(ih-{h})/2,fps={FPS}", s.focus);
        let seek = s.seek.to_string();
        // `name-alto.mp4` and `name-ancho.mp4` already cut, or any picture or video.
        let cut = format!("{}-{}.mp4", s.path, if wide { "ancho" } else { "alto" });
        let path = if std::path::Path::new(&cut).exists() { &cut } else { &s.path };
        // A picture repeated with -stream_loop never gives a frame.
        let again = if path.ends_with(".jpg") { ["-loop", "1"] } else { ["-stream_loop", "-1"] };
        let args = ["-loglevel", "error", again[0], again[1], "-ss", &seek, "-i", path, "-an", "-vf", &f, "-f", "rawvideo", "-pix_fmt", "bgra", "-"];
        Feed { child: Command::new("ffmpeg").args(args).stdout(Stdio::piped()).stdin(Stdio::null()).spawn().expect("ffmpeg"), w, h, last: None }
    }
    fn next(&mut self) -> Image {
        let mut data = vec![0; (self.w * self.h * 4) as usize];
        if self.child.stdout.as_mut().unwrap().read_exact(&mut data).is_ok() {
            self.last = Image::from_pixels(&gpu(), &Pixels { w: self.w, h: self.h, data }).ok();
        }
        self.last.clone().expect("el fondo no tiene cuadros")
    }
}

impl Drop for Feed {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

struct Walls {
    list: HashMap<String, Source>,
    open: HashMap<String, (Feed, u32, Image)>,
    frame: u32,
}

impl Walls {
    fn get(&mut self, name: &str, wide: bool) -> Image {
        let key = format!("{name} {wide}");
        if !self.open.contains_key(&key) {
            let mut f = Feed::new(self.list.get(name).unwrap_or_else(|| panic!("falta el fondo {name}")), wide);
            let i = f.next();
            self.open.insert(key.clone(), (f, self.frame, i));
        }
        let e = self.open.get_mut(&key).unwrap();
        if e.1 != self.frame {
            (e.1, e.2) = (self.frame, e.0.next());
        }
        e.2.clone()
    }
    /// A new frame: what the last one did not use is closed.
    fn step(&mut self) {
        let n = self.frame;
        self.open.retain(|_, e| e.1 == n);
        self.frame += 1;
    }
}

// ---------- Screens ----------

/// Something that paints over a wallpaper with its glass and remembers its springs.
struct Stage {
    ui: Ui,
    pass: Rc<GlassPass>,
    px: (f32, f32),
}

impl Stage {
    fn new(w: f32, h: f32, scale: f32) -> Stage {
        let mut ui = Ui::new(Canvas::new(&gpu(), scale).unwrap());
        ui.window_focus = true;
        Stage { ui, pass: Rc::new(GlassPass::new(&gpu()).unwrap()), px: (w, h) }
    }
    fn paint(&mut self, wall: &Image, dt: f32, f: impl FnOnce(&mut Ui, Rect)) -> Image {
        let g = gpu();
        let s = self.ui.c.scale;
        let all = rect(0.0, 0.0, self.px.0 / s, self.px.1 / s);
        let back = Canvas::offscreen(&g, all.w, all.h, s, Color::BLACK, |c| c.cover(wall, c.bounds(), 0.0, 1.0)).unwrap();
        self.ui.c.backdrop = Some(Rc::new(Backdrop::from_image(&g, &self.pass, &back).unwrap()));
        let t = g.texture(self.px.0 as u32, self.px.1 as u32, false).unwrap();
        self.ui.c.begin(&t, Color::BLACK).unwrap();
        self.ui.c.image(&back, all, 1.0);
        self.ui.begin(dt);
        f(&mut self.ui, all);
        self.ui.end();
        self.ui.c.end().unwrap();
        Image::wrap(&g, t).unwrap()
    }
}

/// 0..1, slowing down at the end.
fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(4)
}

/// The same wallpaper out of focus and darker, for words to be read on it.
fn ground(ui: &mut Ui, all: Rect) {
    let blur = GlassStyle { refraction: 0.0, dispersion: 0.0, frost: 46.0, specular: 0.0, rim: 0.0, rim_shade: 0.0, edge: 0.0, shadow: (0.0, 1.0, 0.0), face: Some(Face::Dark), ..GlassStyle::REGULAR };
    ui.c.glass(all.inset(-40.0), 0.0, &blur);
    ui.c.fill(all, 0.0, Color::hex(0x0B0C0E).a(0.50));
}

fn words(ui: &mut Ui, text: &str, r: Rect, f: &Font, k: f32) {
    if text.is_empty() {
        return;
    }
    for (blur, a) in [(26.0, 0.55), (5.0, 0.35)] {
        ui.c.shadow_begin();
        ui.c.text(text, r, f, Color::WHITE.a(k), Align::Center, VAlign::Middle);
        ui.c.shadow_end(blur, 2.0, Color::BLACK.a(a * k));
    }
    ui.c.text(text, r, f, Color::WHITE.a(k), Align::Center, VAlign::Middle);
}

fn card(ui: &mut Ui, img: &Image, r: Rect, k: f32) {
    let r = r.center(r.w * (0.94 + 0.06 * k), r.h * (0.94 + 0.06 * k));
    ui.c.shadow(r, 44.0, 70.0, 26.0, Color::BLACK.a(0.45 * k));
    ui.c.cover(img, r, 44.0, k);
    ui.c.stroke(r, 44.0, 2.0, Color::WHITE.a(0.20 * k));
}

/// The name of what is being seen.
fn tag(ui: &mut Ui, text: &str, r: Rect) {
    words(ui, text, r, &Font::ui(17.0).weight(620), 1.0);
}

// ---------- What is seen ----------

#[derive(Clone, PartialEq)]
enum Piece {
    /// Nothing but the wallpaper.
    Bare,
    Island(u32),
    Bar(&'static str, &'static str, &'static str),
    Control(&'static str),
    Start(&'static str),
    Desk(&'static str, &'static str),
    Menu,
    Widgets(u32),
    /// Windows as it comes.
    Plain,
}

struct Shot {
    stage: Stage,
    what: Piece,
    time: f32,
    panel: Option<(Box<dyn Panel>, Skin, (f32, f32))>,
    island: Option<View_>,
    step: u32,
}

fn bar_mod(theme: &str, color: &str, edge: &str) -> Mod {
    let mut m = Mod { id: TASKBAR.into(), is_enabled: true, selected_theme: Some(theme.into()), bar_color: color.into(), taskbar_edge: edge.into(), taskbar_align: "center".into(), glass_blur: 30, ..Default::default() };
    m.bar_opacity = if theme == "Lisa" { 92 } else { 78 };
    m
}

thread_local! {
    /// The wallpaper chosen in the menu of the desktop.
    static PICKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static THUMBS: std::cell::RefCell<HashMap<String, Image>> = Default::default();
}

/// Those of the menu of the desktop.
const CHOICES: [(&str, &str); 5] = [("espada", "Espada"), ("tinta", "Tinta"), ("ranitas", "Ranitas"), ("gondola", "Góndola"), ("katana", "Katana")];

fn menu() -> Menu {
    let cards = Rc::new(Cards {
        list: CHOICES.iter().map(|c| (c.0.to_string(), c.1.to_string())).collect(),
        picture: Box::new(|_, k| THUMBS.with(|t| t.borrow().get(k).cloned())),
        on: Box::new(|k| CHOICES[PICKED.get()].0 == k),
        pick: Box::new(|k| PICKED.set(CHOICES.iter().position(|c| c.0 == k).unwrap_or(0))),
    });
    let mut all = deskmenu::entries();
    all[2] = Entry::fold("\u{E7B5}", "Elegir fondo", move || vec![Entry::Cards(cards.clone())]);
    Menu::new(all).sized(324.0, 1e5)
}

impl Shot {
    fn new(what: Piece, px: (f32, f32)) -> Shot {
        let mut panel: Option<(Box<dyn Panel>, Skin, (f32, f32))> = None;
        let mut scale = match what {
            Piece::Island(_) => 1.72,
            Piece::Bar(..) | Piece::Plain => px.0 / 560.0,
            Piece::Desk(..) => px.0 / 1000.0,
            Piece::Widgets(_) | Piece::Bare => px.0 / 560.0,
            _ => 1.0,
        };
        match &what {
            Piece::Control(t) => {
                let m = Mod { id: CONTROL.into(), selected_theme: Some(t.to_string()), glass_blur: 22, ..Default::default() };
                panel = Some((Box::new(Control::new(&m, 900.0)), Skin::glass(0.3, None), (0.0, 0.0)));
            }
            Piece::Start(t) => {
                let mut m = Mod { id: START.into(), ..Default::default() };
                m.dress(t);
                m.glass_blur = 30;
                let mut s = Start::new(&m);
                let list = ["Presupuesto 2027.xlsx", "Portada.png", "Notas del viaje.docx", "Contrato.pdf"].iter().zip(["Ahora", "Hace 12 min", "Hace 3 h", "Ayer"]);
                s.recent = list.map(|(n, w)| (Hit::file(std::path::PathBuf::from(r"C:\Windows").join(n)), w.to_string())).collect();
                panel = Some((Box::new(s), start::skin_of(&m), (0.0, 0.0)));
            }
            Piece::Menu => panel = Some((Box::new(menu()), Skin::glass(0.35, None), (0.0, 0.0))),
            _ => {}
        }
        if let Some((p, _, size)) = &mut panel {
            // As large as it fits.
            let mut ui = Ui::new(Canvas::new(&gpu(), 1.0).unwrap());
            let t = gpu().texture(64, 64, false).unwrap();
            ui.c.begin(&t, Color::BLACK).unwrap();
            ui.begin(1.0);
            *size = p.size(&mut ui);
            ui.end();
            ui.c.end().unwrap();
            let tall = if what == Piece::Menu { size.1 + 113.0 } else { size.1 };
            scale = ((px.0 - 70.0) / size.0).min((px.1 - 70.0) / tall).min(2.3);
        }
        let island = matches!(what, Piece::Island(_)).then(|| {
            let mut v = View_::new(Island { enabled: true, joined: true, theme: "negro".into(), ..Default::default() });
            v.force = Some(State::Mini);
            v
        });
        Shot { stage: Stage::new(px.0, px.1, scale), what, time: 0.0, panel, island, step: 0 }
    }

    fn draw(&mut self, wall: &Image, dt: f32) -> Image {
        self.time += dt;
        let (t, what) = (self.time, self.what.clone());
        let (panel, island, step) = (&mut self.panel, &mut self.island, &mut self.step);
        self.stage.paint(wall, dt, |ui, all| match &what {
            Piece::Bare => {}
            Piece::Plain => {
                // The bar everybody has.
                let r = rect(0.0, all.h - 46.0, all.w, 46.0);
                ui.c.fill(r, 0.0, Color::hex(0xE9EEF5).a(0.94));
                let mut b = velvet_shell::bar::Bar::new(Mod { bar_opacity: 0, ..bar_mod("Transparente", "#E9EEF5", "bottom") }, 3);
                b.items = velvet_shell::sample::items().into_iter().take(5).collect();
                b.status = velvet_shell::sample::status();
                velvet_shell::sample::part(ui, r, |ui| drop(b.paint(ui)));
            }
            Piece::Bar(theme, color, edge) => {
                looks::taskbar(ui, &bar_mod(theme, color, edge), all);
                let side = match *edge {
                    "left" => "A la izquierda",
                    "right" => "A la derecha",
                    "top" => "Arriba",
                    _ => theme,
                };
                if all.h > 200.0 {
                    tag(ui, side, rect(0.0, all.cy() - 20.0, all.w, 40.0));
                }
            }
            Piece::Island(fixed) => {
                let v = island.as_mut().unwrap();
                // At rest, the song, a notice and the volume; or always the same.
                let n = if *fixed > 0 { *fixed } else { [0.0, 1.1, 3.5, 4.5].iter().filter(|s| t >= **s).count() as u32 };
                v.force = Some([State::Mini, State::Player, State::Notify, State::Osd][(n.max(1) - 1) as usize]);
                if n == 3 && *step != 3 {
                    let icon = Image::load(&gpu(), "../resources/VelvetDesktop_IconMaster.png".as_ref(), 128).ok();
                    v.toast(Toast { app: "Calendario".into(), id: String::new(), title: "Cena con Laura".into(), body: "Empieza en 15 minutos".into(), icon });
                }
                if n == 4 {
                    v.osd(Osd::Volume(0.35 + 0.35 * ((t - 4.5) * 0.9).clamp(0.0, 1.0), false));
                }
                *step = n;
                v.draw(ui);
            }
            Piece::Desk(id, theme) => looks::desktop(ui, &Mod { id: id.to_string(), selected_theme: Some(theme.to_string()), glass_blur: 24, ..Default::default() }, all),
            Piece::Widgets(set) => widgets(ui, all, t, *set),
            Piece::Control(_) | Piece::Start(_) => {
                let (p, skin, size) = panel.as_mut().unwrap();
                popup::preview(ui, p.as_mut(), skin, ((all.w - size.0) / 2.0).round(), ((all.h - size.1) / 2.0).round());
            }
            Piece::Menu => {
                let (p, skin, size) = panel.as_mut().unwrap();
                let (x, y) = (((all.w - size.0) / 2.0).round(), ((all.h - size.1 - 113.0) / 2.0).round());
                // An invented hand: it unfolds the pictures, throws them and chooses twice.
                let row = y + 6.0 + 34.0 * 2.5;
                let pic = y + 6.0 + 34.0 * 3.0 + 42.0;
                let path = [(0.0, 300.0, 380.0), (0.9, 90.0, row - y), (1.5, 90.0, row - y), (2.1, 255.0, pic - y), (2.9, 255.0, pic - y), (3.6, 250.0, pic - y), (4.4, 250.0, pic - y)];
                let i = path.iter().rposition(|p| t >= p.0).unwrap_or(0);
                let (a, b) = (path[i], path[(i + 1).min(path.len() - 1)]);
                let k = if b.0 > a.0 { ease((t - a.0) / (b.0 - a.0)) } else { 1.0 };
                let (mx, my) = (x + a.1 + (b.1 - a.1) * k, y + a.2 + (b.2 - a.2) * k);
                ui.event(Event::Move(mx, my));
                for (at, n) in [(1.2, 1), (2.45, 2), (3.9, 3)] {
                    if t >= at && *step < 2 * n - 1 {
                        ui.event(Event::Down(Button::Left));
                        *step = 2 * n - 1;
                    } else if t >= at + 0.08 && *step == 2 * n - 1 {
                        ui.event(Event::Up(Button::Left));
                        *step = 2 * n;
                    }
                }
                popup::preview(ui, p.as_mut(), skin, x, y);
                pointer(ui, mx, my);
            }
        })
    }
}

fn pointer(ui: &mut Ui, x: f32, y: f32) {
    let d = "M0 0 L0 17 L4 13.2 L6.6 19 L9.4 17.8 L6.9 12.2 L12.4 12 Z";
    ui.c.translate(x, y);
    ui.c.shape(d, 2.4, Color::hex(0x111111));
    ui.c.shape(d, 0.0, Color::WHITE);
    ui.c.pop();
}

/// Design, centre (0..1) and size.
fn widgets(ui: &mut Ui, at: Rect, t: f32, set: u32) {
    let all = Rect { x: 0.0, y: 0.0, ..at };
    ui.c.translate(at.x, at.y);
    // The size is what it takes of the width.
    let list: &[(&str, f32, f32, f32)] = match set {
        0 => &[("clock.thin", 0.5, 0.16, 0.74), ("weather.big", 0.25, 0.47, 0.46), ("note.paper", 0.56, 0.50, 0.26), ("music.vinyl", 0.35, 0.82, 0.64), ("date.tategaki", 0.86, 0.62, 0.24)],
        7 => &[("clock.thin", 0.5, 0.14, 0.60), ("weather.big", 0.22, 0.47, 0.42), ("note.paper", 0.57, 0.48, 0.25), ("music.vinyl", 0.33, 0.85, 0.54), ("date.tategaki", 0.87, 0.66, 0.23)],
        1 => &[("date.spaced", 0.5, 0.20, 0.96), ("weather.hours", 0.5, 0.80, 0.9)],
        2 => &[("clock.outline", 0.5, 0.20, 0.9), ("music.wave", 0.5, 0.80, 0.96)],
        3 => &[("clock.orbit", 0.5, 0.26, 0.6), ("date.week", 0.5, 0.83, 0.9)],
        // Wide, for the README.
        10 => &[("clock.thin", 0.20, 0.27, 0.27), ("weather.big", 0.155, 0.53, 0.15), ("music.vinyl", 0.80, 0.72, 0.25), ("date.tategaki", 0.92, 0.32, 0.08)],
        11 => &[("clock.flip", 0.5, 0.5, 0.74)],
        12 => &[("date.script", 0.5, 0.52, 0.86)],
        13 => &[("clock.ring", 0.24, 0.5, 0.36), ("weather.days", 0.70, 0.5, 0.50)],
        14 => &[("music.cassette", 0.30, 0.52, 0.50), ("note.paper", 0.78, 0.5, 0.32)],
        15 => &[("clock.words", 0.5, 0.5, 0.60)],
        16 => &[("art.cat", 0.18, 0.60, 0.26), ("note.todo", 0.82, 0.55, 0.32)],
        17 => &[("date.spaced", 0.5, 0.42, 0.80)],
        18 => &[("date.moon", 0.25, 0.5, 0.32)],
        19 => &[("music.vinyl", 0.29, 0.56, 0.54)],
        5 => &[("date.spaced", 0.5, 0.5, 0.86)],
        6 => &[("weather.hours", 0.5, 0.5, 0.84)],
        _ => &[("date.script", 0.5, 0.24, 0.8), ("note.quote", 0.5, 0.82, 0.86)],
    };
    let d = world::data();
    for (i, (id, x, y, k)) in list.iter().enumerate() {
        let Some(design) = art::find(id) else { continue };
        // At the start there is no time to wait for them.
        let on = if (1..5).contains(&set) { 1.0 } else { ease((t - 0.15 - i as f32 * 0.55) / 0.7) };
        if on <= 0.0 {
            continue;
        }
        ui.scope = 20 + i as u64;
        let p: Placed = art::sample(design, &d);
        let k = k * all.w / design.size.0 * (0.9 + 0.1 * on);
        let (w, h) = (design.size.0 * k, design.size.1 * k);
        ui.c.layer(None, on);
        let r = rect(all.w * x - w / 2.0, all.h * y - h / 2.0 + 14.0 * (1.0 - on), w, h);
        // Its ink, by what is behind, as on the desktop.
        let s = ui.c.scale;
        let behind = ui.c.backdrop.as_ref().map_or(0.3, |b| b.brightness(rect((at.x + r.x) * s, (at.y + r.y) * s, r.w * s, r.h * s)));
        looks::widget(ui, design, &p, r, behind);
        ui.c.unlayer();
    }
    ui.scope = 0;
    ui.c.pop();
}

/// One moment of the film: where it starts inside its scene, the wallpaper and the piece.
type Cut = (f32, &'static str, Piece);

/// Full screen instead of in a card.
fn whole(scene: &str) -> bool {
    matches!(scene, "fondos" | "widgets" | "fin" | "que")
}

fn cuts(scene: &str) -> Vec<Cut> {
    use Piece::*;
    match scene {
        // What Windows brings, and what it can be.
        "gancho" => vec![(0.0, "windows", Plain), (2.9, "tinta", Widgets(1)), (3.5, "espada", Widgets(2)), (4.1, "katana", Widgets(3)), (4.7, "bosque", Widgets(4))],
        "que" => vec![(0.0, "espada", Bare)],
        "fondos" => vec![(0.0, "ranitas", Bare), (1.3, "tinta", Bare), (2.4, "gato", Bare), (3.3, "manga", Bare), (4.1, "gondola", Bare), (4.9, "guerrero", Bare), (5.7, "ranas", Bare)],
        "isla" => vec![(0.0, "katana", Island(0))],
        "barra" => vec![
            (0.0, "bosque", Bar("Isla", "#14261B", "bottom")),
            (1.5, "gato", Bar("Cápsulas", "#2A2A33", "bottom")),
            (2.5, "espada", Bar("Tres islas", "#0E3A66", "bottom")),
            (3.5, "tinta", Bar("Relieve", "#EFE3C4", "bottom")),
            (4.5, "gondola", Bar("Lisa", "#1B1E10", "bottom")),
            (5.4, "ranitas", Bar("Isla", "#0F5A4A", "left")),
            (6.4, "guerrero", Bar("Isla", "#F3F3F4", "top")),
        ],
        "control" => vec![(0.0, "espada", Control("Liquid Glass")), (2.9, "ranitas", Control("Estilo macOS")), (4.4, "gondola", Control("Estilo iPhone")), (5.5, "bosque", Control("Estilo Android"))],
        "inicio" => vec![(0.0, "ranitas", Start("Liquid Glass")), (2.0, "tinta", Start("Tinta")), (3.3, "espada", Start("Panal")), (4.6, "katana", Start("Mosaico"))],
        "widgets" => vec![(0.0, "bosque", Widgets(0))],
        "temas" => vec![(0.0, "espada", Desk(GLASSOS, "GlassOS Claro")), (0.0, "gondola", Desk(DESKTOP, "Bosque")), (3.9, "ranitas", Desk(GLASSOS, "GlassOS Claro")), (3.9, "katana", Desk(GLASSOS, "GlassOS Oscuro"))],
        "menu" => vec![(0.0, "espada", Menu)],
        _ => vec![(0.0, "espada", Bare)],
    }
}

// ---------- The film ----------

struct Film {
    walls: Walls,
    stage: Stage,
    shots: Vec<((usize, usize), Shot)>,
    logo: Image,
    caps: Vec<(f32, f32, String)>,
    scenes: Vec<(String, f32)>,
}

impl Film {
    fn frame(&mut self, t: f32, dt: f32) -> Image {
        let n = self.scenes.iter().rposition(|s| t >= s.1).unwrap_or(0);
        let (name, at) = self.scenes[n].clone();
        let (own, all_cuts, full) = (t - at, cuts(&name), whole(&name));
        let two = name == "temas";
        let now: Vec<usize> = if two && own >= all_cuts[2].0 { vec![2, 3] } else if two { vec![0, 1] } else { vec![all_cuts.iter().rposition(|c| own >= c.0).unwrap_or(0)] };
        self.shots.retain(|s| s.0.0 == n && now.contains(&s.0.1));
        self.walls.step();
        let mut pics = vec![];
        for i in &now {
            let (from, mut wall, what) = all_cuts[*i].clone();
            if what == Piece::Menu {
                wall = CHOICES[PICKED.get()].0;
            }
            let px = if two { (CARD.w, 430.0) } else if full { (W, H) } else { (CARD.w, CARD.h) };
            let img = self.walls.get(wall, two);
            if !self.shots.iter().any(|s| s.0 == (n, *i)) {
                self.shots.push(((n, *i), Shot::new(what.clone(), px)));
            }
            let s = &mut self.shots.iter_mut().find(|s| s.0 == (n, *i)).unwrap().1;
            let pic = if what == Piece::Bare { img.clone() } else if full { s.draw_inside(&img, CARD, dt) } else { s.draw(&img, dt) };
            pics.push((img, pic, own - from));
        }
        let cap = self.caps.iter().find(|c| t >= c.0 && t < c.1).cloned();
        let logo = self.logo.clone();
        let back = pics[0].0.clone();
        self.stage.paint(&back, dt, |ui, all| {
            if full {
                // Slowly closer, so a still moment is never quite still.
                let k = 1.0 + 0.02 * pics[0].2.max(0.0);
                if name == "fondos" {
                    ui.c.zoom(k.min(1.2), all.cx(), all.cy());
                    ui.c.cover(&pics[0].1, all, 0.0, 1.0);
                    ui.c.pop();
                } else {
                    ui.c.cover(&pics[0].1, all, 0.0, 1.0);
                }
            } else {
                ground(ui, all);
                for (i, p) in pics.iter().enumerate() {
                    let r = if two { rect(CARD.x, CARD.y + i as f32 * 450.0, CARD.w, 430.0) } else { CARD };
                    // The first one comes in; the next ones just change.
                    let k = if own - p.2 < 0.01 { ease((own - i as f32 * 0.25) / 0.55) } else { 1.0 };
                    card(ui, &p.1, r, k);
                }
            }
            match name.as_str() {
                "que" | "fin" => {
                    ui.c.fill(all, 0.0, Color::hex(0x0B0C0E).a(0.30));
                    brand(ui, &logo, ease(own / 0.6), name == "fin");
                }
                _ => {}
            }
            if let Some((a, _, text)) = &cap {
                let k = ease((t - a) / 0.22);
                // It fits in two lines.
                let mut f = DISPLAY;
                while ui.c.measure(text, &f, 780.0).1 > f.size * 2.6 {
                    f.size -= 4.0;
                }
                words(ui, text, rect(150.0, 236.0 + 14.0 * (1.0 - k), 780.0, 200.0), &f, k);
            }
        })
    }
}

impl Shot {
    /// Widgets of a whole screen stay where phones do not cover them.
    fn draw_inside(&mut self, wall: &Image, at: Rect, dt: f32) -> Image {
        self.time += dt;
        let (t, what) = (self.time, self.what.clone());
        self.stage.paint(wall, dt, |ui, all| {
            if let Piece::Widgets(n) = what {
                let k = all.w / W;
                widgets(ui, rect(at.x * k, at.y * k, at.w * k, at.h * k), t, n);
            }
        })
    }
}

fn brand(ui: &mut Ui, logo: &Image, k: f32, end: bool) {
    let y = if end { 560.0 } else { 640.0 } + 30.0 * (1.0 - k);
    ui.c.layer(None, k);
    ui.c.image(logo, rect(W / 2.0 - 120.0, y, 240.0, 240.0), 1.0);
    words(ui, "Velvet Desktop", rect(130.0, y + 262.0, 820.0, 120.0), &DISPLAY.size(98.0), 1.0);
    if end {
        words(ui, "Gratis para Windows 10 y 11", rect(130.0, y + 388.0, 820.0, 60.0), &Font::ui(40.0).weight(560), 1.0);
        let r = rect(220.0, y + 490.0, 640.0, 96.0);
        ui.c.fill(r, 30.0, Color::hex(0xFBFAF7));
        ui.c.text("github.com/WormSlice/VelvetDesktop", r, &Font::ui(33.0).weight(650).track(-8.0), Color::hex(0x16171A), Align::Center, VAlign::Middle);
    }
    ui.c.unlayer();
}

// ---------- The posters ----------

/// File, two lines, what it is, wallpaper of the back and its pieces.
type Poster = (&'static str, &'static str, &'static str, &'static str, Vec<(&'static str, Piece, Rect)>);

fn posters() -> Vec<Poster> {
    use Piece::*;
    const A: Rect = rect(130.0, 550.0, 800.0, 680.0);
    let left = |y: f32, h: f32| rect(130.0, y, 390.0, h);
    let right = |y: f32, h: f32| rect(540.0, y, 390.0, h);
    let row = |y: f32, h: f32| rect(130.0, y, 800.0, h);
    vec![
        ("01-tu-escritorio", "Tu Windows,\na tu manera", "Fondos, widgets, barra y menús a tu gusto", "espada", vec![("ranitas", Desk(GLASSOS, "GlassOS Claro"), row(550.0, 461.0)), ("gondola", Widgets(5), left(1031.0, 199.0)), ("bosque", Widgets(6), right(1031.0, 199.0))]),
        ("02-isla", "Una isla\nque cambia contigo", "Tu música, tus avisos y el volumen", "katana", vec![("tinta", Island(2), row(550.0, 330.0)), ("espada", Island(3), row(900.0, 190.0)), ("ranitas", Island(4), row(1110.0, 120.0))]),
        ("03-control", "Centro de control\nde cristal", "Estilo Mac, iPhone, Android y más", "ranitas", vec![("espada", Control("Estilo macOS"), left(550.0, 680.0)), ("gondola", Control("Estilo iPhone"), right(550.0, 680.0))]),
        ("04-barras", "Ocho barras\nde tareas", "Del color que quieras y en cualquier lado", "gato", vec![("bosque", Bar("Cápsulas", "#14261B", "bottom"), row(550.0, 155.0)), ("espada", Bar("Tres islas", "#0E3A66", "bottom"), row(725.0, 155.0)), ("tinta", Bar("Relieve", "#EFE3C4", "bottom"), row(900.0, 155.0)), ("ranitas", Bar("Isla", "#0F5A4A", "bottom"), row(1075.0, 155.0))]),
        ("05-widgets", "Widgets\nen tu fondo", "Hora, clima, música, notas y fotos", "bosque", vec![]),
        ("06-inicio", "Quince menús\nde inicio", "Elige el diseño, el color y la transparencia", "gondola", vec![("tinta", Start("Tinta"), left(550.0, 680.0)), ("espada", Start("Liquid Glass"), right(550.0, 330.0)), ("katana", Start("Panal"), right(900.0, 330.0))]),
        ("07-fondos", "Tu anime favorito,\nen movimiento", "Videos, gifs e imágenes de fondo", "manga", vec![("ranitas", Bare, left(550.0, 330.0)), ("tinta", Bare, right(550.0, 330.0)), ("espada", Bare, left(900.0, 330.0)), ("guerrero", Bare, right(900.0, 330.0))]),
        ("08-clic-derecho", "Cambia todo\ncon un clic derecho", "Fondos, temas y widgets sin abrir nada más", "tinta", vec![("espada", Menu, A)]),
    ]
}

fn poster(film: &mut Film, p: &Poster) -> Image {
    let mut pics = vec![];
    for (wall, what, r) in &p.4 {
        let wide = r.w / r.h > 1.3;
        film.walls.step();
        let img = film.walls.get(wall, wide);
        PICKED.set(0);
        let mut s = Shot::new(what.clone(), (r.w, r.h));
        let mut pic = img.clone();
        if *what != Piece::Bare {
            for _ in 0..if *what == Piece::Menu { 66 } else { 130 } {
                pic = s.draw(&img, 1.0 / 30.0);
            }
        }
        pics.push((pic, *r));
    }
    film.walls.step();
    let back = film.walls.get(p.3, false);
    let logo = film.logo.clone();
    let mut stage = Stage::new(W, H, 1.0);
    let bare = p.4.is_empty();
    let inside = bare.then(|| {
        let mut s = Shot::new(Piece::Widgets(7), (W, H));
        (0..130).map(|_| s.draw_inside(&back, rect(130.0, 530.0, 800.0, 700.0), 1.0 / 30.0)).last().unwrap()
    });
    stage.paint(&back, 0.0, |ui, all| {
        if let Some(i) = &inside {
            ui.c.cover(i, all, 0.0, 1.0);
        }
        // The wallpaper as it is, only a little darker under the words.
        ui.c.fill(all, 0.0, Color::hex(0x0B0C0E).a(if bare { 0.10 } else { 0.38 }));
        let f = DISPLAY.size(86.0).lead(1.08);
        let say = |ui: &mut Ui, t: &str, r: Rect, f: &Font, v: VAlign| {
            for (blur, a) in [(30.0, 0.6), (8.0, 0.35)] {
                ui.c.shadow_begin();
                ui.c.text(t, r, f, Color::WHITE, Align::Left, v);
                ui.c.shadow_end(blur, 2.0, Color::BLACK.a(a));
            }
            ui.c.text(t, r, f, Color::WHITE, Align::Left, v);
        };
        say(ui, p.1, rect(150.0, 228.0, 790.0, 190.0), &f, VAlign::Top);
        say(ui, p.2, rect(152.0, 440.0, 790.0, 50.0), &Font::ui(36.0).weight(560), VAlign::Middle);
        for (pic, r) in &pics {
            let round = 34.0;
            ui.c.shadow(*r, round, 40.0, 14.0, Color::BLACK.a(0.35));
            ui.c.cover(pic, *r, round, 1.0);
            ui.c.stroke(*r, round, 1.5, Color::WHITE.a(0.18));
        }
        // Whoever it is from and where to get it, over what TikTok covers.
        ui.c.image(&logo, rect(148.0, 1262.0, 104.0, 104.0), 1.0);
        say(ui, "Velvet Desktop, gratis", rect(272.0, 1262.0, 660.0, 54.0), &DISPLAY.size(42.0), VAlign::Middle);
        say(ui, "github.com/WormSlice/VelvetDesktop", rect(272.0, 1316.0, 660.0, 46.0), &Font::ui(33.0).weight(620).track(-8.0), VAlign::Middle);
    })
}

/// The pictures of the README: whole desktops and sheets of real pieces.
fn readme(film: &mut Film, out: &std::path::Path) {
    use Piece::*;
    let save = |name: &str, i: &Image| image::save(&gpu(), &i.tex, &out.join(name)).unwrap();
    let mut wall = |name: &str| {
        film.walls.step();
        film.walls.get(name, true)
    };
    // A desktop with its bar, its island and its widgets.
    let mut stage = Stage::new(1920.0, 1080.0, 1.25);
    let mut island = View_::new(velvet_core::island::Island { enabled: true, joined: true, theme: "negro".into(), ..Default::default() });
    island.force = Some(State::Player);
    let back = wall("tinta");
    let m = bar_mod("Isla", "#F4EAD2", "bottom");
    let hero = (0..140).map(|i| stage.paint(&back, 1.0 / 30.0, |ui, all| {
        widgets(ui, all, i as f32 / 30.0, 10);
        looks::taskbar(ui, &m, all);
        island.draw(ui);
    }));
    save("hero.jpg", &hero.last().unwrap());

    // GlassOS with its control centre.
    let back = wall("ranitas");
    let mut c = control::Control::new(&Mod { id: CONTROL.into(), selected_theme: Some("Estilo macOS".into()), glass_blur: 22, ..Default::default() }, 900.0);
    let m = Mod { id: GLASSOS.into(), selected_theme: Some("GlassOS Claro".into()), glass_blur: 24, ..Default::default() };
    let mut stage = Stage::new(1920.0, 1080.0, 1.25);
    let glass = (0..90).map(|_| stage.paint(&back, 1.0 / 30.0, |ui, all| {
        looks::desktop(ui, &m, all);
        let w = c.size(ui).0;
        popup::preview(ui, &mut c, &Skin::glass(0.3, None), all.w - w - 12.0, 40.0);
    }));
    save("glassos.jpg", &glass.last().unwrap());

    // Sheets: how many by row, the height of each one and what they show.
    let bar = |w, t, c, e| (w, Bar(t, c, e));
    let sheets: [(&str, &str, usize, f32, Vec<(&str, Piece)>); 3] = [
        ("widgets.jpg", "bosque", 3, 330.0, vec![("espada", Widgets(11)), ("estrellas", Widgets(13)), ("sakura", Widgets(14)), ("gondola", Widgets(12)), ("tinta", Widgets(16)), ("bosque", Widgets(15)), ("lago", Widgets(17)), ("gato", Widgets(18)), ("ranitas", Widgets(19))]),
        ("mods.jpg", "gato", 2, 200.0, vec![bar("bosque", "Cápsulas", "#14261B", "bottom"), bar("espada", "Tres islas", "#0E3A66", "bottom"), bar("tinta", "Relieve", "#EFE3C4", "bottom"), bar("ranitas", "Isla", "#0F5A4A", "bottom"), bar("gondola", "Lisa", "#1B1E10", "bottom"), bar("sakura", "Cristal", "#F7E6EA", "bottom"), bar("katana", "Línea", "#15151A", "bottom"), bar("lago", "Transparente", "#123047", "bottom")]),
        ("centros.jpg", "ranas", 3, 620.0, vec![("ranitas", Control("Estilo macOS")), ("espada", Control("Estilo GNOME")), ("gondola", Control("Estilo KDE")), ("bosque", Control("Estilo Android")), ("katana", Control("Estilo Galaxy")), ("sakura", Control("Estilo iPhone"))]),
    ];
    let sheet = |back: &Image, n: usize, tall: f32, pics: &[Image]| {
        let rows = pics.len().div_ceil(n);
        let w = (1920.0 - 30.0 * (n + 1) as f32) / n as f32;
        let mut s = Stage::new(1920.0, rows as f32 * (tall + 30.0) + 30.0, 1.0);
        s.paint(back, 0.0, |ui, all| {
            ground(ui, all);
            for (i, p) in pics.iter().enumerate() {
                let r = rect(30.0 + (i % n) as f32 * (w + 30.0), 30.0 + (i / n) as f32 * (tall + 30.0), w, tall);
                ui.c.cover(p, r, 24.0, 1.0);
                ui.c.stroke(r, 24.0, 1.5, Color::WHITE.a(0.16));
            }
        })
    };
    for (name, back, n, tall, list) in sheets {
        let w = (1920.0 - 30.0 * (n + 1) as f32) / n as f32;
        let pics: Vec<Image> = list
            .into_iter()
            .map(|(b, what)| {
                let img = wall(b);
                let mut s = Shot::new(what, (w, tall));
                (0..90).map(|_| s.draw(&img, 1.0 / 30.0)).last().unwrap()
            })
            .collect();
        save(name, &sheet(&wall(back), n, tall, &pics));
        println!("{name}");
    }
    // The sets, each on a wallpaper of its tone.
    let pics: Vec<Image> = velvet_core::mods::LOOKS
        .iter()
        .zip(["gato", "sakura", "espada", "bosque", "gondola", "estrellas", "lago", "ranas"])
        .map(|(l, b)| {
            let img = wall(b);
            let mut s = Stage::new(930.0, 523.0, 930.0 / 1536.0);
            (0..60).map(|_| s.paint(&img, 1.0 / 30.0, |ui, all| looks::look(ui, l, all))).last().unwrap()
        })
        .collect();
    save("conjuntos.jpg", &sheet(&wall("gondola"), 2, 513.0, &pics));
}

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let g = Gpu::new()?;
    set_gpu(&g);
    desk::DETACHED.store(true, std::sync::atomic::Ordering::Relaxed);
    control::set_brightness_shown(Some(0.7));
    sys::net::set_sample();
    apps::start();
    let read = |i: usize| std::fs::read_to_string(&a[i]).unwrap();
    let (mut caps, mut scenes, mut end) = (vec![], vec![], 0.0f32);
    for l in read(1).lines() {
        let p: Vec<&str> = l.split('|').collect();
        let n = |i: usize| p[i].parse::<f32>().unwrap();
        match p[0] {
            "scene" => scenes.push((p[1].to_string(), n(2))),
            "cap" => caps.push((n(1), n(2), p[3].replace('/', "\n"))),
            _ => end = n(1),
        }
    }
    let list = read(2).lines().map(|l| l.split('|').collect::<Vec<_>>()).filter(|p| p.len() == 4).map(|p| (p[0].to_string(), Source { path: p[1].into(), seek: p[2].parse().unwrap(), focus: p[3].parse().unwrap() })).collect();
    let mut walls = Walls { list, open: HashMap::new(), frame: 0 };
    for (k, _) in CHOICES {
        let i = walls.get(k, true);
        THUMBS.with(|t| t.borrow_mut().insert(k.into(), i));
    }
    world::update(Topic::Music, |d| {
        *d = velvet_art::Data::sample();
        d.music.cover = THUMBS.with(|t| t.borrow().get("katana").cloned());
        d.music.title = "Mañana tranquila".into();
        d.music.artist = "Estudio en casa".into();
        if let Some(w) = &mut d.weather {
            w.city = "Medellín".into();
        }
    });
    window::timer(2500, false, || {
        velvet_shell::sample::items().iter().for_each(|i| drop(apps::icon(&i.icon)));
        velvet_shell::sample::mine().iter().for_each(|i| drop(apps::icon(&i.icon)));
        for p in start::pins() {
            if let Some(a) = apps::all().iter().find(|a| a.id.eq_ignore_ascii_case(&p)) {
                apps::icon(&a.path());
            }
        }
        apps::all().iter().take(200).for_each(|a| drop(apps::icon(&a.path())));
    });
    let logo = Image::load(&g, "../resources/VelvetDesktop_IconMaster.png".as_ref(), 512)?;
    let n = |i: usize, d: f32| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (from, to) = (n(4, 0.0), n(5, end));
    let out = a[3].clone();
    let state = std::cell::RefCell::new(Some(Film { walls, stage: Stage::new(W, H, 1.0), shots: vec![], logo, caps, scenes }));
    window::timer(7000, false, move || {
        let Some(mut film) = state.borrow_mut().take() else { return };
        if !out.ends_with(".mp4") {
            std::fs::create_dir_all(&out).unwrap();
            if out.ends_with("readme") {
                readme(&mut film, std::path::Path::new(&out));
                window::exit();
            }
            for p in posters().iter().filter(|p| a.get(4).is_none_or(|w| p.0.contains(w.as_str()))) {
                let i = poster(&mut film, p);
                image::save(&gpu(), &i.tex, &std::path::Path::new(&out).join(format!("{}.png", p.0))).unwrap();
                println!("{}", p.0);
            }
            window::exit();
        }
        let fps = FPS.to_string();
        let args = ["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "bgra", "-s", "1080x1920", "-r", &fps, "-i", "-", "-c:v", "h264_nvenc", "-preset", "p5", "-cq", "17", "-b:v", "0", "-pix_fmt", "yuv420p", "-color_range", "tv", "-movflags", "+faststart", &out];
        let mut e = Command::new("ffmpeg").args(args).stdin(Stdio::piped()).spawn().expect("ffmpeg");
        let clock = std::time::Instant::now();
        let (first, last) = ((from * FPS) as u32, (to * FPS) as u32);
        for i in first..last {
            world::update(Topic::Bands, |d| {
                let t = i as f32 / FPS;
                for (n, b) in d.bands.iter_mut().enumerate() {
                    let n = n as f32;
                    *b = (0.55 + 0.45 * (t * (3.1 + n * 0.37) + n).sin()) * (0.55 + 0.45 * (t * 6.3 + n * 0.2).sin().abs()) * (1.0 - n / 90.0);
                }
            });
            let img = film.frame(i as f32 / FPS, 1.0 / FPS);
            if (i - first) % 60 == 59 {
                println!("{} a {:.0} ms", i, clock.elapsed().as_secs_f32() * 1000.0 / (i - first + 1) as f32);
            }
            e.stdin.as_mut().unwrap().write_all(&image::read(&gpu(), &img.tex).unwrap().data).unwrap();
        }
        drop(e.stdin.take());
        let _ = e.wait();
        println!("{} cuadros en {:.0} s", last - first, clock.elapsed().as_secs_f32());
        window::exit();
    });
    window::run();
    Ok(())
}
