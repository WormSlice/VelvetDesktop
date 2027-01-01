//! Pictures of the real pieces of the desktop, drawn with the options as they are now. They are kept until something
//! changes, and at most one is made in each frame.
use std::cell::Cell;
use std::collections::HashMap;
use std::path::PathBuf;
use velvet_art::widgets as art;
use velvet_core::island::Island;
use velvet_core::mods::{self, Look, Mod};
use velvet_core::widgets::Placed;
use velvet_gfx::{Align, Color, Font, GlassStyle, Image, Rect, Ui, VAlign, image, rect, ui};
use velvet_shell::bar::{Bar, Status};
use velvet_shell::control::Control;
use velvet_shell::desktop::{Dock, Style, Top};
use velvet_shell::find::Hit;
use velvet_shell::fx::{Effect, Player};
use velvet_shell::island::{State, View_};
use velvet_shell::popup::{self, Panel};
use velvet_shell::sample::{items, part, status};
use velvet_shell::skin::Skin;
use velvet_shell::start::Start;
use velvet_shell::{apps, small, world};

pub enum What<'a> {
    Bar(&'a Mod),
    Start(&'a Mod),
    Control(&'a Mod),
    Desktop(&'a Mod),
    Island(&'a Island, State),
    Explorer(&'a Mod),
    /// Any of the tools: each one draws its own example.
    Tool(&'a Mod),
    Effect(usize),
    Guide,
    Pinned,
    /// Widgets alone.
    Widgets(&'a [Placed]),
    Look(&'a Look),
}

struct Shot {
    key: u64,
    icons: u32,
    img: Image,
}

#[derive(Default)]
pub struct Shots {
    made: HashMap<u64, Shot>,
    busy: bool,
}

thread_local! {
    /// Grows when icons or pictures arrive: what was drawn without them is drawn again.
    static ICONS: Cell<u32> = const { Cell::new(0) };
}

pub fn icons_arrived() {
    ICONS.set(ICONS.get() + 1);
}

impl Shots {
    /// Call it once at the start of each frame.
    pub fn frame(&mut self) {
        self.busy = false;
    }

    /// `size` on the window, with the desktop seen at `zoom`. `wall` is the wallpaper and `name` which one it is.
    pub fn get(&mut self, ui: &mut Ui, place: &str, what: &What, wall: Option<(&Image, &str)>, size: (f32, f32), zoom: f32) -> Option<Image> {
        let (wall, name) = wall?;
        let text = match what {
            What::Bar(m) | What::Start(m) | What::Control(m) | What::Desktop(m) | What::Explorer(m) | What::Tool(m) => serde_json::to_string(m).unwrap_or_default(),
            What::Island(i, s) => format!("{}{s:?}", serde_json::to_string(i).unwrap_or_default()),
            What::Look(l) => l.id.into(),
            What::Widgets(l) => serde_json::to_string(l).unwrap_or_default(),
            What::Effect(n) => n.to_string(),
            What::Guide | What::Pinned => String::new(),
        };
        let key = ui::id((text, name, size.0 as i32, size.1 as i32, (ui.c.scale * 100.0) as i32));
        let id = ui::id(place);
        let icons = ICONS.get();
        let fits = self.made.get(&id).is_some_and(|s| s.key == key && (s.icons == icons || matches!(what, What::Effect(_))));
        if !fits && self.busy {
            ui.animate();
        } else if !fits {
            self.busy = true;
            let img = match what {
                What::Effect(n) => effect(*n, wall),
                _ => ui::snapshot(&velvet_shell::gpu(), size.0 / zoom, size.1 / zoom, ui.c.scale * zoom, wall, 10, |ui| draw(ui, what)),
            };
            match img {
                Ok(img) => drop(self.made.insert(id, Shot { key, icons, img })),
                Err(e) => velvet_shell::log(&format!("vista previa de {place}: {}", e.message())),
            }
        }
        self.made.get(&id).map(|s| s.img.clone())
    }
}

/// The best moment of each animation, over the wallpaper.
fn effect(n: usize, wall: &Image) -> velvet_gfx::Result<Image> {
    let gpu = velvet_shell::gpu();
    let (e, t) = [(Effect::Sword, 2.6), (Effect::Hole, 3.4), (Effect::Dust, 1.6)][n.min(2)];
    let p = Player::new(&gpu, e, &image::read(&gpu, &wall.tex)?, None, vec![])?;
    p.draw(t)?;
    Ok(p.out.clone())
}

pub fn edge_of(m: &Mod) -> u32 {
    match m.taskbar_edge.as_str() {
        "left" => 0,
        "top" => 1,
        "right" => 2,
        _ => 3,
    }
}

pub fn taskbar(ui: &mut Ui, m: &Mod, room: Rect) {
    let edge = edge_of(m);
    let mut bar = Bar::new(m.clone(), edge);
    // Small places show fewer programs.
    let n = (room.w / 105.0).clamp(3.0, 7.0) as usize;
    bar.items = items().into_iter().take(n).collect();
    let mut s = status();
    s.time = Status::now(m.show_seconds).time;
    bar.status = s;
    let t = bar.thickness();
    let at = match edge {
        0 => rect(room.x, room.y, t, room.h),
        1 => rect(room.x, room.y, room.w, t),
        2 => rect(room.right() - t, room.y, t, room.h),
        _ => rect(room.x, room.bottom() - t, room.w, t),
    };
    part(ui, at, |ui| drop(bar.paint(ui)));
}

fn panel(ui: &mut Ui, p: &mut dyn Panel, skin: &Skin) {
    let (w, h) = p.size(ui);
    let r = ui.c.bounds();
    // The tall ones are shown smaller, whole.
    let k = (r.h * 0.97 / h).min(r.w * 0.97 / w).min(p.zoom());
    ui.c.zoom(k, r.cx(), r.cy());
    popup::preview(ui, p, skin, ((r.w - w) / 2.0).round(), ((r.h - h) / 2.0).round());
    ui.c.pop();
}

fn draw(ui: &mut Ui, what: &What) {
    let all = ui.c.bounds();
    match what {
        What::Bar(m) => taskbar(ui, m, all),
        What::Start(m) => {
            let mut s = Start::new(m);
            if m.disabled_parts.iter().all(|p| p != "recent") {
                let names = ["Presupuesto 2027.xlsx", "Portada.png", "Notas del viaje.docx", "Contrato.pdf"];
                s.recent = names.iter().zip(["Ahora", "Hace 12 min", "Hace 3 h", "Ayer"]).map(|(n, w)| (Hit::file(PathBuf::from(r"C:\Windows").join(n)), w.to_string())).collect();
            }
            panel(ui, &mut s, &velvet_shell::start::skin_of(m));
        }
        What::Control(m) => panel(ui, &mut Control::new(m, all.h), &Skin::of_panel(m)),
        What::Desktop(m) => {
            let style = Style::of(m);
            if m.show_top_bar != Some(false) {
                let mut top = Top::new(style);
                (top.app, top.spaces, top.status) = ("Velvet Desktop".into(), (3, 0), status());
                let h = top.height();
                ui.scope = 1;
                part(ui, rect(0.0, 0.0, all.w, h), |ui| drop(top.paint(ui)));
            }
            let mut dock = Dock::new(m);
            dock.items = items();
            dock.items.truncate((all.w / 100.0).clamp(3.0, 7.0) as usize);
            let h = dock.height();
            ui.scope = 2;
            if m.dock_magnify != Some(false) {
                ui.mouse = Some((all.w / 2.0 - 40.0, all.h - 40.0));
            }
            part(ui, rect(0.0, all.h - h, all.w, h), |ui| drop(dock.paint(ui)));
            (ui.scope, ui.mouse) = (0, None);
        }
        What::Island(i, s) => {
            let mut v = View_::new(Island { hidden: false, enabled: true, ..(*i).clone() });
            v.force = Some(*s);
            v.draw(ui);
        }
        What::Explorer(m) => explorer(ui, m, all.center(all.w * 0.72, all.h * 0.74)),
        What::Tool(m) => drop(velvet_shell::extra::sample(ui, m)),
        What::Guide => panel(ui, &mut small::Guide, &Skin::glass(0.85, None)),
        What::Pinned => panel(ui, &mut small::Note("\u{E718}", "Siempre visible".into()), &Skin::glass(0.8, None)),
        What::Look(l) => look(ui, l, all),
        What::Widgets(l) => place(ui, l, all, 0.3),
        What::Effect(_) => {}
    }
}

/// Explorer cannot be drawn by us: a sketch of one of its windows with the tone and the transparency chosen.
fn explorer(ui: &mut Ui, m: &Mod, r: Rect) {
    let tone = Color::parse(&m.bar_color).unwrap_or(Color::hex(match m.theme() {
        "Negro" => 0x08080A,
        "Azul noche" => 0x0A1430,
        "Morado" => 0x240E34,
        "Vino" => 0x300A14,
        _ => 0x202226,
    }));
    ui.c.shadow(r, 10.0, 34.0, 14.0, Color::BLACK.a(0.4));
    let g = GlassStyle { refraction: 0.0, frost: 34.0, specular: 0.0, shadow: (0.0, 1.0, 0.0), ..GlassStyle::REGULAR };
    ui.c.glass(r, 10.0, &g);
    ui.c.fill(r, 10.0, tone.a(0.58));
    // The window itself lets that much light through.
    let own = 1.0 - m.glass_blur as f32 * 0.0035;
    ui.c.fill(r, 10.0, Color::hex(0x1B1B1D).a(0.72 * own));
    ui.c.stroke(r, 10.0, 1.0, Color::WHITE.a(0.10));
    let ink = Color::WHITE.a(own);
    let f = Font::ui(13.0);
    ui.c.fill(rect(r.x + 170.0, r.y + 12.0, r.w - 300.0, 30.0), 6.0, Color::WHITE.a(0.07));
    ui.c.text("Este equipo", rect(r.x + 184.0, r.y + 12.0, 200.0, 30.0), &f, ink, Align::Left, VAlign::Middle);
    for (i, g) in ["\u{E921}", "\u{E922}", "\u{E8BB}"].into_iter().enumerate() {
        ui.c.icon(g, rect(r.right() - 120.0 + i as f32 * 38.0, r.y + 10.0, 34.0, 34.0), 10.0, ink);
    }
    ui.c.fill(rect(r.x, r.y + 54.0, r.w, 1.0), 0.0, Color::WHITE.a(0.08));
    let names = [("\u{E8A5}", "Documentos"), ("\u{E896}", "Descargas"), ("\u{E91B}", "Imágenes"), ("\u{E8D6}", "Música"), ("\u{E714}", "Vídeos")];
    for (i, (g, n)) in names.into_iter().enumerate() {
        let b = rect(r.x + 10.0, r.y + 66.0 + i as f32 * 36.0, 150.0, 34.0);
        if b.bottom() > r.bottom() {
            break;
        }
        if i == 0 {
            ui.c.fill(b, 6.0, Color::WHITE.a(0.09));
        }
        ui.c.icon(g, rect(b.x + 8.0, b.y, 20.0, b.h), 15.0, ink);
        ui.c.text(n, rect(b.x + 38.0, b.y, 110.0, b.h), &f, ink, Align::Left, VAlign::Middle);
    }
    let cols = ((r.w - 190.0) / 104.0).floor().max(1.0);
    for i in 0..10 {
        let b = rect(r.x + 184.0 + (i as f32 % cols) * 104.0, r.y + 70.0 + (i as f32 / cols).floor() * 104.0, 92.0, 92.0);
        if b.bottom() > r.bottom() {
            break;
        }
        if let Some(p) = apps::icon(r"C:\Windows") {
            ui.c.image(&p, rect(b.cx() - 27.0, b.y, 54.0, 54.0), own);
        }
        let n = ["Proyectos", "Viaje", "Facturas", "Fotos", "Recetas", "Diseños", "Libros", "Música", "Curso", "Varios"][i];
        ui.c.text(n, rect(b.x, b.y + 58.0, b.w, 22.0), &f, ink, Align::Center, VAlign::Middle);
    }
}

pub fn bar_of(l: &Look) -> Mod {
    let mut m = Mod { id: mods::TASKBAR.into(), is_enabled: true, selected_theme: Some(l.bar.into()), bar_color: l.color.into(), taskbar_edge: l.edge.into(), taskbar_align: l.align.into(), ..Default::default() };
    if l.bar == "Lisa" || l.bar == "Línea" {
        m.bar_opacity = 82;
    }
    m
}

fn place(ui: &mut Ui, list: &[Placed], all: Rect, behind: f32) {
    let k = all.w / 1536.0;
    for (i, p) in list.iter().enumerate() {
        let Some(design) = art::find(&p.id) else { continue };
        ui.scope = 10 + i as u64;
        let (w, h) = (design.size.0 * p.scale * k, design.size.1 * p.scale * k);
        widget(ui, design, p, rect(all.w * p.x - w / 2.0, all.h * p.y - h / 2.0, w, h), behind);
    }
    ui.scope = 0;
}

fn look(ui: &mut Ui, l: &Look, all: Rect) {
    let d = world::data();
    let mut list = crate::mods::widgets_of(l);
    for p in &mut list {
        if let Some(design) = art::find(&p.id) {
            let own = std::mem::take(&mut p.options);
            p.options = art::sample(design, &d).options;
            p.options.extend(own);
        }
    }
    place(ui, &list, all, if l.id == "dia" { 0.72 } else { 0.3 });
    ui.scope = 1;
    let mut v = View_::new(Island { enabled: true, joined: true, theme: l.island.into(), ..Default::default() });
    v.force = Some(State::Mini);
    v.draw(ui);
    ui.scope = 2;
    taskbar(ui, &bar_of(l), all);
    ui.scope = 0;
}

/// A widget drawn inside `r`, which keeps its proportions.
pub fn widget(ui: &mut Ui, d: &art::Design, p: &Placed, r: Rect, behind: f32) {
    let k = r.w / d.size.0;
    let data = world::data();
    ui.c.translate(r.x, r.y);
    ui.c.zoom(k, 0.0, 0.0);
    let picture = |path: &str, size: u32| if size == 0 { apps::icon(path) } else { apps::thumbnail(path, size) };
    let (quiet, mouse) = (ui.quiet, ui.mouse);
    ui.quiet = true;
    let look = mouse.map_or((0.0, 0.0), |(x, y)| ((x - r.cx()) / k, (y - r.cy()) / k));
    art::paint(d, ui, &data, p, behind, look, &picture);
    (ui.quiet, ui.mouse) = (quiet, mouse);
    ui.c.pop();
    ui.c.pop();
}
