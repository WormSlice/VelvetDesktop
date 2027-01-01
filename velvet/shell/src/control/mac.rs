//! The control centre of macOS: loose pieces of crystal on a grid of four columns. The person chooses which ones, in what
//! order and how large, and any program can be one of them.
use super::*;
use crate::{desktop, find, tasks};
use serde::{Deserialize, Serialize};
use velvet_gfx::controls::{Scroll, TextField};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_D, VK_LWIN, VK_S, VK_TAB, VK_V};

const FILE: &str = "control_center.json";
const CELL: f32 = 67.0;
const AIR: f32 = 10.0;
const WIDE: f32 = 4.0 * CELL + 3.0 * AIR;
const FOOT: f32 = 26.0;
/// Least room for what can be added: the search box and one row.
const SHELF: f32 = 138.0;
const APP: &str = "app:";

/// One piece: what it is, and how many columns and rows it takes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Item {
    what: String,
    w: u8,
    h: u8,
}

fn first() -> Vec<Item> {
    [("wifi", 2, 1), ("media", 2, 2), ("bluetooth", 2, 1), ("airplane", 2, 1), ("windows", 1, 1), ("capture", 1, 1), ("dark", 2, 1), ("quiet", 2, 1), ("light", 4, 1), ("sound", 4, 1)]
        .map(|(what, w, h)| Item { what: what.into(), w, h })
        .to_vec()
}

struct Kind {
    key: &'static str,
    glyph: &'static str,
    name: &'static str,
    act: Option<Do>,
}

const fn k(key: &'static str, glyph: &'static str, name: &'static str, act: Do) -> Kind {
    Kind { key, glyph, name, act: Some(act) }
}

const KINDS: [Kind; 24] = [
    k("wifi", "\u{E701}", "Wi-Fi", Do::Wifi),
    k("bluetooth", "\u{E702}", "Bluetooth", Do::Bluetooth),
    k("airplane", "\u{E709}", "Modo avión", Do::Open("ms-settings:network-airplanemode")),
    Kind { key: "media", glyph: "\u{E8D6}", name: "Música", act: None },
    Kind { key: "light", glyph: "\u{E706}", name: "Pantalla", act: None },
    Kind { key: "sound", glyph: "\u{E767}", name: "Sonido", act: None },
    k("dark", "\u{E793}", "Modo oscuro", Do::Dark),
    k("quiet", "\u{E708}", "No molestar", Do::Open("ms-settings:quiethours")),
    k("windows", "\u{E7C4}", "Ventanas", Do::Run(|| if desktop::is_on() { desktop::views::overview() } else { tasks::press(&[VK_LWIN, VK_TAB]) })),
    k("desktop", "\u{E7F4}", "Escritorio", Do::Run(|| tasks::press(&[VK_LWIN, VK_D]))),
    k("capture", "\u{E722}", "Captura", Do::Run(|| crate::extra::shot::open(false))),
    k("color", "\u{EF3C}", "Color", Do::Run(|| crate::extra::shot::open(true))),
    k("clipboard", "\u{E77F}", "Portapapeles", Do::Run(|| tasks::press(&[VK_LWIN, VK_V]))),
    k("project", "\u{EBC6}", "Proyectar", Do::Open("ms-settings-displays-topology:projection")),
    k("night", "\u{F08C}", "Luz nocturna", Do::Open("ms-settings:nightlight")),
    k("saver", "\u{E8BE}", "Ahorro", Do::Open("ms-settings:batterysaver")),
    k("pause", "\u{E769}", "Pausar fondo", Do::Pause),
    k("next", "\u{E893}", "Otro fondo", Do::Run(crate::next_wallpaper)),
    k("search", "\u{E721}", "Buscar", Do::Run(|| if desktop::is_on() { desktop::search() } else { tasks::press(&[VK_LWIN, VK_S]) })),
    k("lock", "\u{E72E}", "Bloquear", Do::Run(|| crate::sys::user::power(crate::sys::user::Power::Lock))),
    k("access", "\u{E776}", "Accesibilidad", Do::Open("ms-settings:easeofaccess")),
    k("tasks", "\u{E9D9}", "Tareas", Do::Open("taskmgr.exe")),
    k("settings", "\u{E713}", "Ajustes", Do::Open("ms-settings:")),
    k("velvet", "\u{E771}", "Velvet", Do::Run(|| crate::open_app(""))),
];

fn kind(what: &str) -> Option<&'static Kind> {
    KINDS.iter().find(|k| k.key == what)
}

fn sizes(what: &str) -> &'static [(u8, u8)] {
    match what {
        "media" => &[(2, 2), (4, 1), (2, 1)],
        "light" | "sound" => &[(4, 1), (2, 1)],
        _ => &[(2, 1), (1, 1)],
    }
}

/// Column and row of each one: the first hole where it fits, in order.
fn pack(list: &[Item]) -> Vec<(usize, usize)> {
    let mut full: Vec<[bool; 4]> = vec![];
    list.iter()
        .map(|i| {
            let (w, h) = (i.w as usize, i.h as usize);
            for y in 0.. {
                while full.len() < y + h {
                    full.push([false; 4]);
                }
                for x in 0..=4 - w {
                    if (y..y + h).all(|r| full[r][x..x + w].iter().all(|b| !b)) {
                        full[y..y + h].iter_mut().for_each(|r| r[x..x + w].fill(true));
                        return (x, y);
                    }
                }
            }
            unreachable!()
        })
        .collect()
}

fn rows(list: &[Item]) -> usize {
    pack(list).iter().zip(list).map(|(at, i)| at.1 + i.h as usize).max().unwrap_or(0)
}

/// Whether one more of this size leaves room to go on adding.
fn room(list: &[Item], height: f32, (w, h): (u8, u8)) -> bool {
    let mut l = list.to_vec();
    l.push(Item { what: String::new(), w, h });
    rows(&l) as f32 * (CELL + AIR) + AIR + FOOT + SHELF <= height
}

pub(super) struct Board {
    items: Vec<Item>,
    edit: bool,
    /// What is being moved, and where it was taken.
    drag: Option<(String, (f32, f32))>,
    /// Over which one it was last: it only makes room once.
    over: Option<String>,
    query: TextField,
    scroll: Scroll,
}

impl Board {
    pub fn load() -> Board {
        let mut items: Vec<Item> = velvet_core::load::<Option<Vec<Item>>>(FILE).unwrap_or_else(first);
        // Only what is still known, once, and with one of its sizes.
        let mut seen = vec![];
        items.retain(|i| (i.what.starts_with(APP) || kind(&i.what).is_some()) && sizes(&i.what).contains(&(i.w, i.h)) && !seen.contains(&i.what) && { seen.push(i.what.clone()); true });
        Board { items, edit: false, drag: None, over: None, query: TextField::default(), scroll: Scroll::default() }
    }

    fn save(&self) {
        if !crate::desk::DETACHED.load(std::sync::atomic::Ordering::Relaxed)
            && let Err(e) = velvet_core::save(FILE, &Some(&self.items))
        {
            crate::log(&format!("centro de control: {e}"));
        }
    }

    /// Without the brightness where the screen has none to change.
    fn shown(&self, bright: bool) -> Vec<Item> {
        self.items.iter().filter(|i| bright || self.edit || i.what != "light").cloned().collect()
    }

    pub fn editing(mut self) -> Board {
        self.edit = true;
        self
    }
}

impl Control {
    /// Ready to change its pieces, for the reviewing pictures.
    pub fn editing(mut self) -> Control {
        self.board = self.board.editing();
        self
    }

    /// What there is and how large, for the reviewing pictures.
    pub fn pieces(&self) -> String {
        self.board.items.iter().map(|i| format!("{} {}x{}", i.what, i.w, i.h)).collect::<Vec<_>>().join(", ")
    }

    fn grid_height(&self, bright: bool) -> f32 {
        let n = rows(&self.board.shown(bright)).max(1) as f32;
        n * CELL + (n - 1.0) * AIR
    }

    fn shelf_height(&self, grid: f32) -> f32 {
        (self.height - grid - 2.0 * AIR - FOOT).clamp(SHELF, 300.0)
    }

    pub(super) fn mac_size(&self, ui: &mut Ui, bright: bool) -> (f32, f32) {
        let grid = self.grid_height(bright);
        let more = if self.board.edit { self.shelf_height(grid) + AIR } else { 0.0 };
        let h = grid + AIR + FOOT + more;
        (WIDE, ui.spring(ui::id("mac-h"), h, 0.28, 1.0).round())
    }

    pub(super) fn mac(&mut self, ui: &mut Ui, b: &mut Rect, ink: Ink, bright: bool) {
        let list = self.board.shown(bright);
        let places = pack(&list);
        let edit = self.board.edit;
        let slot = |n: usize| {
            let ((x, y), i) = (places[n], &list[n]);
            let side = |n: u8| n as f32 * CELL + (n - 1) as f32 * AIR;
            rect(b.x + x as f32 * (CELL + AIR), b.y + y as f32 * (CELL + AIR), side(i.w), side(i.h))
        };
        let moving = self.board.drag.as_ref().map(|d| d.0.clone());
        // The one in the hand goes last, over the rest.
        let mut order: Vec<usize> = (0..list.len()).collect();
        order.sort_by_key(|n| moving.as_ref() == Some(&list[*n].what));
        let mut change = None;
        for n in order {
            let (i, to) = (&list[n], slot(n));
            let id = ui::id(("piece", &i.what));
            let held = moving.as_ref() == Some(&i.what);
            let mut r = Rect {
                x: b.x + ui.spring(ui::id((id, "x")), to.x - b.x, 0.3, 0.86),
                y: b.y + ui.spring(ui::id((id, "y")), to.y - b.y, 0.3, 0.86),
                w: ui.spring(ui::id((id, "w")), to.w, 0.3, 0.9),
                h: ui.spring(ui::id((id, "h")), to.h, 0.3, 0.9),
            };
            if held && let (Some((_, grab)), Some((mx, my))) = (&self.board.drag, ui.mouse) {
                (r.x, r.y) = (mx - grab.0, my - grab.1);
                ui.keep(ui::id((id, "x")), r.x - b.x);
                ui.keep(ui::id((id, "y")), r.y - b.y);
            }
            let was = std::mem::replace(&mut ui.quiet, edit);
            self.piece(ui, i, r, ink);
            ui.quiet = was;
            if !edit {
                continue;
            }
            let a = ui.area(id, r);
            if a.held && self.board.drag.is_none() && let Some((mx, my)) = ui.mouse && (mx - ui.press.0).abs() + (my - ui.press.1).abs() > 5.0 {
                self.board.drag = Some((i.what.clone(), (ui.press.0 - r.x, ui.press.1 - r.y)));
            }
            if held && !a.held {
                change = Some(Change::Drop);
            }
            if moving.is_none() {
                let round = |ui: &mut Ui, name: &str, x: f32, y: f32, glyph: &str| {
                    let c = rect(x - 10.0, y - 10.0, 20.0, 20.0);
                    let (a, _, c) = ui.pressable(ui::id((id, name)), c);
                    ui.c.shadow(c, 10.0, 5.0, 1.0, Color::BLACK.a(0.3));
                    ui.c.circle(c.cx(), c.cy(), c.w / 2.0, Color::WHITE);
                    ui.c.icon(glyph, c, 9.0, Color::hex(0x2A2B30));
                    a.clicked
                };
                if round(ui, "less", r.x + 7.0, r.y + 7.0, "\u{E738}") {
                    change = Some(Change::Less(i.what.clone()));
                }
                if round(ui, "size", r.right() - 7.0, r.bottom() - 7.0, "\u{E740}") {
                    change = Some(Change::Size(i.what.clone()));
                }
            }
        }
        // The rest make room for the one in the hand.
        if let (Some(m), Some((mx, my))) = (&moving, ui.mouse) {
            let under = (0..list.len()).find(|n| slot(*n).contains(mx, my)).map(|n| list[n].what.clone());
            if under != self.board.over {
                self.board.over = under.clone();
                if let Some(u) = under.filter(|u| u != m) {
                    let at = |w: &str| self.board.items.iter().position(|i| i.what == w);
                    if let (Some(from), Some(to)) = (at(m), at(&u)) {
                        let i = self.board.items.remove(from);
                        self.board.items.insert(to, i);
                        ui.animate();
                    }
                }
            }
        }
        b.cut_top(self.grid_height(bright) + AIR);
        self.mac_foot(ui, b.cut_top(FOOT), ink);
        if edit {
            b.cut_top(AIR);
            let h = self.shelf_height(self.grid_height(bright));
            let r = Rect { h, ..*b };
            if let Some(what) = self.shelf(ui, r, ink) {
                change = Some(Change::More(what));
            }
            b.cut_top(h);
        }
        if let Some(c) = change {
            self.change(c);
            ui.animate();
        }
    }

    fn change(&mut self, c: Change) {
        let l = &mut self.board.items;
        match c {
            Change::Less(what) => l.retain(|i| i.what != what),
            Change::Size(what) => {
                if let Some(i) = l.iter_mut().find(|i| i.what == what) {
                    let all = sizes(&what);
                    let now = all.iter().position(|s| *s == (i.w, i.h)).unwrap_or(0);
                    (i.w, i.h) = all[(now + 1) % all.len()];
                }
            }
            Change::More(what) => {
                // The largest of its sizes that there is still room for.
                if let Some(size) = sizes(&what).iter().find(|s| self.fits(**s)) {
                    self.board.items.push(Item { what, w: size.0, h: size.1 });
                }
            }
            Change::Drop => (self.board.drag, self.board.over) = (None, None),
            Change::Reset => *l = first(),
        }
        self.board.save();
    }

    fn fits(&self, size: (u8, u8)) -> bool {
        room(&self.board.items, self.height, size)
    }

    fn pill(&self, ui: &mut Ui, name: &str, text: &str, cx: f32, r: Rect, ink: Ink) -> bool {
        let f = Font::ui(12.0).weight(600);
        let w = ui.c.measure(text, &f, 300.0).0 + 26.0;
        let (a, h, q) = ui.pressable(ui::id(name), rect(cx - w / 2.0, r.y, w, r.h));
        let i = self.block(ui, q, q.h / 2.0, ink);
        ui.c.fill(q, q.h / 2.0, i.text.fade(0.10 + 0.08 * h));
        ui.c.text(text, q, &f, i.text, Align::Center, VAlign::Middle);
        a.clicked
    }

    fn mac_foot(&mut self, ui: &mut Ui, r: Rect, ink: Ink) {
        let edit = self.board.edit;
        if edit && self.pill(ui, "reset", "Restablecer", r.cx() - 46.0, r, ink) {
            self.change(Change::Reset);
        }
        if self.pill(ui, "edit", if edit { "Listo" } else { "Editar controles" }, r.cx() + if edit { 52.0 } else { 0.0 }, r, ink) {
            self.board.edit = !edit;
            (self.board.drag, self.mixer) = (None, false);
            self.board.query.set("");
            ui.animate();
        }
    }

    /// Everything that can be added: the controls and the programs of the computer.
    fn shelf(&mut self, ui: &mut Ui, r: Rect, ink: Ink) -> Option<String> {
        let ink = self.block(ui, r, 26.0, ink);
        let mut b = r.inset(12.0);
        let f = b.cut_top(32.0);
        ui.c.fill(f, 16.0, ink.text.fade(0.12));
        ui.c.icon("\u{E721}", rect(f.x + 6.0, f.y, 24.0, f.h), 12.0, ink.soft());
        if ui.field(ui::id("find"), rect(f.x + 32.0, f.y, f.w - 44.0, f.h), &mut self.board.query, "Añade un control o una app", &Font::ui(12.5), ink).changed {
            self.board.scroll.to = 0.0;
        }
        b.cut_top(8.0);
        let q = find::plain(self.board.query.text.trim());
        let all = apps::all();
        let fits = |name: &str| q.is_empty() || find::score(&find::plain(name), &q) > 0;
        let free = |what: &str| !self.board.items.iter().any(|i| i.what == what);
        let mut list: Vec<(String, &str, &str)> = KINDS.iter().filter(|k| free(k.key) && fits(k.name)).map(|k| (k.key.to_string(), k.glyph, k.name)).collect();
        list.extend(all.iter().map(|a| (format!("{APP}{}", a.id), "", a.name.as_str())).filter(|a| free(&a.0) && fits(a.2)));
        if !self.fits((1, 1)) {
            ui.c.text("No cabe nada más. Quita algo o hazlo más pequeño", b, &Font::ui(12.5).wrap(), ink.soft(), Align::Center, VAlign::Middle);
            return None;
        }
        list.retain(|a| sizes(&a.0).iter().any(|s| self.fits(*s)));
        if list.is_empty() {
            ui.c.text("No hay nada con ese nombre", b, &Font::ui(12.5), ink.soft(), Align::Center, VAlign::Middle);
            return None;
        }
        const TALL: f32 = 74.0;
        let (id, w) = (ui::id("shelf"), b.w / 4.0);
        let dy = ui.scrolled(id, &self.board.scroll);
        let mut out = None;
        ui.clip(b);
        for (n, (what, glyph, name)) in list.iter().enumerate() {
            let c = rect(b.x + (n % 4) as f32 * w, b.y + (n / 4) as f32 * TALL - dy, w, TALL);
            if c.bottom() < b.y || c.y > b.bottom() {
                continue;
            }
            let (a, h, z) = ui.pressable(ui::id(("add", what)), c);
            let o = rect(z.cx() - 21.0, z.y + 4.0, 42.0, 42.0);
            ui.c.circle(o.cx(), o.cy(), 21.0, ink.text.fade(0.13 + 0.10 * h));
            if glyph.is_empty() {
                self.app_icon(ui, what, name, o.inset(9.0), ink);
            } else {
                ui.c.icon(glyph, o, 16.0, ink.text);
            }
            ui.c.text(name, rect(c.x + 2.0, o.bottom() + 5.0, c.w - 4.0, 15.0), &Font::ui(10.5).weight(520), ink.text, Align::Center, VAlign::Middle);
            if a.clicked {
                out = Some(what.clone());
            }
        }
        ui.unclip();
        ui.scroll(id, b, list.len().div_ceil(4) as f32 * TALL, &mut self.board.scroll, ink);
        out
    }

    fn app_icon(&self, ui: &mut Ui, what: &str, name: &str, r: Rect, ink: Ink) {
        match apps::icon(&format!("shell:AppsFolder\\{}", &what[APP.len()..])) {
            Some(p) => ui.c.image(&p, r, 1.0),
            None => crate::bar::letter(ui, r, name, ink.text),
        }
    }

    // ---------- The pieces ----------

    fn piece(&mut self, ui: &mut Ui, i: &Item, r: Rect, ink: Ink) {
        match i.what.as_str() {
            "media" => self.mac_media(ui, r, (i.w, i.h), ink),
            "light" | "sound" => {
                let ink = self.block(ui, r, 26.0, ink);
                let light = i.what == "light";
                let name = if light { "Pantalla" } else { "Sonido" };
                ui.c.text(name, rect(r.x + 16.0, r.y + 9.0, r.w - 32.0, 18.0), &Font::ui(12.5).weight(620), ink.text, Align::Left, VAlign::Middle);
                let mut line = rect(r.x + 14.0, r.y + 28.0, r.w - 28.0, 26.0);
                if light {
                    self.mac_light(ui, line, ink);
                } else {
                    if i.w == 4 {
                        line.w -= 34.0;
                        let m = rect(r.right() - 40.0, line.cy() - 13.0, 26.0, 26.0);
                        ui.c.circle(m.cx(), m.cy(), 13.0, ink.text.fade(0.16));
                        if ui.icon_button(ui::id("mix"), m, if self.mixer { "\u{E70E}" } else { "\u{E9E9}" }, 11.0, ink).clicked {
                            self.mixer = !self.mixer;
                        }
                    }
                    self.mac_sound(ui, line, ink);
                }
            }
            what => self.mac_button(ui, what, r, i.w == 1, ink),
        }
    }

    fn mac_button(&self, ui: &mut Ui, what: &str, r: Rect, small: bool, ink: Ink) {
        let all = apps::all();
        let (glyph, name, act) = match (kind(what), what.strip_prefix(APP)) {
            (Some(k), _) => (k.glyph, k.name, k.act),
            (_, Some(id)) => ("", all.iter().find(|a| a.id == id).map_or("App", |a| a.name.as_str()), None),
            _ => return,
        };
        let (on, text) = act.map_or((false, String::new()), |a| self.state(a));
        let (a, h, r) = ui.pressable(ui::id(("mac", what)), r);
        let lit = ui.on(ui::id(("maclit", what)), on);
        let k = r.h / 2.0;
        let ink = self.block(ui, r, k, ink);
        ui.c.fill(r, k, ink.text.fade(0.09 * h));
        // Lit: a full circle that stands out on either face.
        let c = if small { r.center(r.h, r.h) } else { rect(r.x + 12.0, r.cy() - 19.0, 38.0, 38.0) };
        let (rest, size) = if small { (0.0, 20.0) } else { (if glyph.is_empty() { 0.0 } else { 0.16 }, 16.0) };
        let (paper, mark) = if ink.on_dark() { (Color::WHITE, self.accent) } else { (self.accent, Color::WHITE) };
        ui.c.circle(c.cx(), c.cy(), c.w / 2.0, ink.text.fade(rest).mix(paper, lit));
        if glyph.is_empty() {
            self.app_icon(ui, what, name, c.center(30.0, 30.0), ink);
        } else {
            ui.c.icon(glyph, c, size, ink.text.mix(mark, lit));
        }
        if !small {
            let t = rect(c.right() + 8.0, r.y, r.right() - c.right() - 14.0, r.h);
            let f = Font::ui(12.5).weight(620);
            if text.is_empty() {
                ui.c.text(name, t, &f, ink.text, Align::Left, VAlign::Middle);
            } else {
                ui.c.text(name, rect(t.x, t.cy() - 17.0, t.w, 17.0), &f, ink.text, Align::Left, VAlign::Middle);
                ui.c.text(&text, rect(t.x, t.cy(), t.w - 4.0, 16.0), &Font::ui(11.5), ink.text, Align::Left, VAlign::Middle);
            }
        }
        if a.clicked {
            match (act, what.strip_prefix(APP)) {
                (Some(a), _) => self.run(a),
                (_, Some(id)) => {
                    let path = format!("shell:AppsFolder\\{id}");
                    window::timer(0, false, move || {
                        popup::close_all();
                        apps::launch(&path);
                    });
                }
                _ => {}
            }
        }
    }

    fn mac_media(&self, ui: &mut Ui, r: Rect, size: (u8, u8), ink: Ink) {
        let ink = self.block(ui, r, 26.0, ink);
        let m = world::data().music;
        let title = if m.active { m.title.as_str() } else { "Nada sonando" };
        let (bold, thin) = (Font::ui(12.5).weight(620), Font::ui(11.5));
        let (l, mid) = (Align::Left, VAlign::Middle);
        if size == (2, 2) {
            let c = rect(r.x + 14.0, r.y + 14.0, 40.0, 40.0);
            self.cover(ui, c, 9.0, ink);
            ui.c.text(title, rect(c.x, c.bottom() + 7.0, r.w - 28.0, 17.0), &bold, ink.text, l, mid);
            ui.c.text(&m.artist, rect(c.x, c.bottom() + 23.0, r.w - 28.0, 16.0), &thin, ink.text, l, mid);
            crate::start::music_buttons(ui, r.cx() - 55.0, r.bottom() - 43.0, 35.0, m.playing, ink);
        } else {
            let c = rect(r.x + 13.0, r.cy() - 19.0, 38.0, 38.0);
            self.cover(ui, c, 9.0, ink);
            let keys = if size.0 == 4 { 116.0 } else { 10.0 };
            let w = r.right() - c.right() - 9.0 - keys;
            if m.artist.is_empty() {
                ui.c.text(title, rect(c.right() + 9.0, r.y, w, r.h), &bold, ink.text, l, mid);
            } else {
                ui.c.text(title, rect(c.right() + 9.0, r.cy() - 17.0, w, 17.0), &bold, ink.text, l, mid);
                ui.c.text(&m.artist, rect(c.right() + 9.0, r.cy(), w, 16.0), &thin, ink.text, l, mid);
            }
            if size.0 == 4 {
                crate::start::music_buttons(ui, r.right() - 118.0, r.cy() - 17.0, 34.0, m.playing, ink);
            } else if ui.area(ui::id("media"), r).clicked {
                crate::sys::music::send(crate::sys::music::Cmd::Toggle);
            }
        }
        if m.playing && m.length > 0.0 {
            ui.after(1.0);
        }
    }

    /// A thin line that fills with white, between what it is at its least and at its most.
    fn hair(&self, ui: &mut Ui, name: &str, r: Rect, v: f32, ends: (&str, &str), ink: Ink) -> (Option<f32>, bool) {
        let (least, most) = (rect(r.x, r.y, 20.0, r.h), rect(r.right() - 20.0, r.y, 20.0, r.h));
        let t = rect(r.x + 26.0, r.y, r.w - 52.0, r.h);
        let id = ui::id(name);
        let a = ui.area(id, t);
        let mut out = None;
        if a.held && let Some((x, _)) = ui.mouse {
            out = Some(((x - t.x) / t.w).clamp(0.0, 1.0));
        } else if a.hover && ui.wheel != 0.0 {
            out = Some((v + ui.wheel * 0.05).clamp(0.0, 1.0));
        }
        let v = out.unwrap_or(v).clamp(0.0, 1.0);
        let key = ui::id((id, "v"));
        let s = if a.held {
            ui.keep(key, v);
            v
        } else {
            ui.spring(key, v, 0.22, 1.0).clamp(0.0, 1.0)
        };
        let h = 5.0 + 4.0 * ui.on(ui::id((id, "in")), a.hover || a.held);
        let line = rect(t.x, t.cy() - h / 2.0, t.w, h);
        ui.c.fill(line, h / 2.0, ink.text.fade(0.24));
        ui.c.layer_round(line, h / 2.0, 1.0);
        ui.c.fill(Rect { w: line.w * s, ..line }, 0.0, ink.text);
        ui.c.unlayer();
        ui.c.icon(ends.1, most, 15.0, ink.text);
        let b = ui.area(ui::id((id, "least")), least);
        ui.c.icon(ends.0, least, 12.0, ink.text);
        (out, b.clicked)
    }

    pub(super) fn mac_sound(&self, ui: &mut Ui, r: Rect, ink: Ink) {
        let (v, muted) = world::read(|d| (d.pc.volume, d.pc.muted));
        let (new, icon) = self.hair(ui, "vol", r, if muted { 0.0 } else { v }, (if muted { "\u{E74F}" } else { "\u{E992}" }, "\u{E995}"), ink);
        if let Some(n) = new {
            if muted {
                audio::set_mute(false);
            }
            audio::set_volume(n);
        } else if icon {
            audio::set_mute(!muted);
        }
    }

    fn mac_light(&self, ui: &mut Ui, r: Rect, ink: Ink) {
        let v = BRIGHT.with(|b| b.get());
        if let (Some(n), _) = self.hair(ui, "bri", r, v.unwrap_or(1.0), ("\u{EC8A}", "\u{E706}"), ink)
            && v.is_some()
        {
            BRIGHT.with(|b| b.set(Some(n)));
            brightness::set(n);
        }
    }
}

enum Change {
    Less(String),
    Size(String),
    More(String),
    Drop,
    Reset,
}

#[test]
fn pieces_take_the_first_hole() {
    let l = first();
    let at = pack(&l);
    assert_eq!(at[..6], [(0, 0), (2, 0), (0, 1), (0, 2), (2, 2), (3, 2)]);
    assert_eq!(rows(&l), 6);
    // No two share a cell, whatever the order.
    for turn in 0..l.len() {
        let mut l = l.clone();
        l.rotate_left(turn);
        let mut seen = std::collections::HashSet::new();
        for ((x, y), i) in pack(&l).into_iter().zip(&l) {
            assert!(x + i.w as usize <= 4);
            for c in 0..i.w as usize * i.h as usize {
                assert!(seen.insert((x + c % i.w as usize, y + c / i.w as usize)));
            }
        }
    }
    assert!(KINDS.iter().enumerate().all(|(n, k)| KINDS[..n].iter().all(|o| o.key != k.key)) && l.iter().all(|i| kind(&i.what).is_some()));
}

#[test]
fn a_last_row_fills_up() {
    let (mut l, mut n) = (first(), 0);
    // Room for seven rows, and the first ones take six.
    while room(&l, 7.0 * (CELL + AIR) + AIR + FOOT + SHELF, (1, 1)) {
        l.push(Item { what: n.to_string(), w: 1, h: 1 });
        n += 1;
    }
    assert_eq!((n, rows(&l)), (4, 7));
}
