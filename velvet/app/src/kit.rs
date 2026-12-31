//! What every page of the window shares: colours, rows of options, and the road to the running program.
use crate::App;
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::{Sender, channel};
use velvet_gfx::controls::{Ink, Kind};
use velvet_gfx::window::{Window, post};
use velvet_gfx::{Align, Color, Font, Image, Rect, Ui, VAlign, rect, ui};
use velvet_shell::popup::{self, Entry, Place};
use velvet_shell::skin::Skin;
use windows::Win32::Foundation::POINT;
use windows::Win32::Graphics::Gdi::ClientToScreen;

pub const DISPLAY: &str = "Segoe UI Variable Display";

/// The colours of the window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub ink: Ink,
    pub base: Color,
}

impl Look {
    pub fn new(dark: bool, accent: Color) -> Look {
        let (base, text) = if dark { (Color::hex(0x121215), Color::hex(0xF4F4F6)) } else { (Color::hex(0xF3F3F6), Color::hex(0x18181C)) };
        Look { ink: Ink::new(text, accent), base }
    }
    pub fn dark(&self) -> bool {
        self.ink.on_dark()
    }
    /// Menus and dialogs, over the rest.
    pub fn raised(&self) -> Color {
        if self.dark() { Color::hex(0x222227) } else { Color::WHITE }
    }
}

type Job = Box<dyn FnOnce(&mut App)>;

thread_local! {
    static WIN: RefCell<Option<Rc<Window>>> = const { RefCell::new(None) };
    static INBOX: RefCell<Vec<Job>> = const { RefCell::new(vec![]) };
    static ROAD: RefCell<Option<Sender<Order>>> = const { RefCell::new(None) };
    /// What was picked in a drop-down list, for the row it belongs to.
    static PICK: RefCell<Option<(u64, usize)>> = const { RefCell::new(None) };
}

pub fn set_window(w: &Rc<Window>) {
    WIN.with(|x| *x.borrow_mut() = Some(w.clone()));
}

pub fn window() -> Option<Rc<Window>> {
    WIN.with(|w| w.borrow().clone())
}

/// Does something with the whole app at the start of the next frame.
pub fn later(f: impl FnOnce(&mut App) + 'static) {
    INBOX.with(|i| i.borrow_mut().push(Box::new(f)));
    redraw();
}

pub fn inbox() -> Vec<Job> {
    INBOX.with(|i| i.take())
}

pub fn redraw() {
    if let Some(w) = window() {
        w.redraw();
    }
}

type Order = (Value, Option<Box<dyn FnOnce(Option<Value>) + Send>>);

fn road(o: Order) {
    ROAD.with(|r| {
        let mut r = r.borrow_mut();
        let tx = r.get_or_insert_with(|| {
            let (tx, rx) = channel::<Order>();
            // One at a time and in order.
            std::thread::spawn(move || {
                for (order, then) in rx {
                    let a = velvet_shell::pipe::ask(&order);
                    if let Some(f) = then {
                        post(move || f(a));
                    }
                }
            });
            tx
        });
        let _ = tx.send(o);
    });
}

/// Sends an order to the program that runs on the desktop.
pub fn tell(order: Value) {
    road((order, None));
}

/// The same, with something to do with the answer.
pub fn ask(order: Value, then: impl FnOnce(Option<Value>) + Send + 'static) {
    road((order, Some(Box::new(then))));
}

/// The colours offered everywhere: the automatic one, black, white and the vivid ones.
pub fn swatches() -> Vec<Option<Color>> {
    [None, Some(0x101013), Some(0xF4F4F6)].into_iter().chain(velvet_gfx::controls::SWATCHES.map(Some)).map(|c| c.map(Color::hex)).collect()
}

/// A page without the strip of the title, where its scroll bar goes.
pub fn under_title(r: Rect) -> Rect {
    rect(r.x, crate::TOP, r.w, r.h - crate::TOP)
}

/// A part of the window, in pixels of the screen.
pub fn on_screen(r: Rect) -> Rect {
    let Some(w) = window() else { return r };
    let (mut p, s) = (POINT::default(), w.scale());
    unsafe {
        let _ = ClientToScreen(w.hwnd, &mut p);
    }
    rect(p.x as f32 + r.x * s, p.y as f32 + r.y * s, r.w * s, r.h * s)
}

pub fn menu(at: Rect, look: &Look, v: Vec<Entry>) {
    let (at, skin) = (on_screen(at), Skin::Solid(look.raised()));
    velvet_gfx::window::timer(0, false, move || popup::menu(Place { anchor: at, edge: 1, gap: 6.0 }, skin, v.iter().map(Entry::copy).collect()));
}

/// Names, the chosen one underlined; the line slides from one to the other.
pub fn tabs(ui: &mut Ui, id: &str, x: f32, y: f32, list: &[&str], now: usize, ink: Ink) -> (Option<usize>, f32) {
    let (mut at, mut out) = (x, None);
    let f = Font::ui(14.0).weight(600);
    let (mut lx, mut lw) = (x, 0.0);
    for (i, t) in list.iter().enumerate() {
        let w = ui.c.measure(t, &f, 1e3).0;
        let b = rect(at - 8.0, y, w + 16.0, 34.0);
        let (a, h, _) = ui.pressable(ui::id((id, i)), b);
        let on = ui.on(ui::id((id, "on", i)), i == now);
        ui.c.text(t, rect(at, y, w + 4.0, 32.0), &f, ink.text.fade(0.55 + 0.2 * h + 0.45 * on), Align::Left, VAlign::Middle);
        if i == now {
            (lx, lw) = (at, w);
        }
        if a.clicked && i != now {
            out = Some(i);
        }
        at += w + 26.0;
    }
    let lx = ui.spring(ui::id((id, "x")), lx, 0.3, 0.86);
    let lw = ui.spring(ui::id((id, "w")), lw, 0.3, 0.86);
    ui.c.fill(rect(lx, y + 30.0, lw, 2.5), 1.25, ink.accent);
    (out, at)
}

/// A box to look something up.
pub fn search(ui: &mut Ui, id: &str, r: Rect, f: &mut velvet_gfx::controls::TextField, hint: &str, ink: Ink) -> bool {
    let id = ui::id(id);
    ui.c.fill(r, r.h / 2.0, ink.fill());
    ui.c.icon("\u{E721}", rect(r.x + 8.0, r.y, 26.0, r.h), 13.0, ink.soft());
    let e = ui.field(id, rect(r.x + 38.0, r.y, r.w - 66.0, r.h), f, hint, &Font::ui(13.5), ink);
    let on = ui.on(ui::id((id, "on")), e.focused);
    ui.c.stroke(r, r.h / 2.0, 1.4, ink.accent.fade(on));
    if !f.text.is_empty() && ui.icon_button(ui::id((id, "clear")), rect(r.right() - 30.0, r.cy() - 12.0, 24.0, 24.0), "\u{E711}", 10.0, ink).clicked {
        f.set("");
        return true;
    }
    e.changed
}

/// Options one below the other: name and explanation at the left, control at the right, a thin line between them.
pub struct Rows<'a> {
    pub ui: &'a mut Ui,
    pub ink: Ink,
    pub x: f32,
    pub w: f32,
    pub y: f32,
    pub look: Look,
    first: bool,
}

const NAME: Font = Font::ui(14.0).weight(500);
const ABOUT: Font = Font::ui(12.5).wrap().lead(1.35);

impl<'a> Rows<'a> {
    pub fn new(ui: &'a mut Ui, look: Look, r: Rect) -> Rows<'a> {
        Rows { ui, ink: look.ink, look, x: r.x, w: r.w, y: r.y, first: true }
    }

    pub fn title(&mut self, t: &str) {
        self.y += if self.first { 0.0 } else { 26.0 };
        self.ui.c.text(t, rect(self.x, self.y, self.w, 26.0), &Font::new(DISPLAY, 17.0, 650), self.ink.text, Align::Left, VAlign::Middle);
        self.y += 32.0;
        self.first = true;
    }

    /// Only words.
    pub fn text(&mut self, t: &str) {
        let h = self.ui.c.measure(t, &ABOUT, self.w).1;
        self.ui.c.text(t, rect(self.x, self.y, self.w, h + 4.0), &ABOUT, self.ink.soft(), Align::Left, VAlign::Top);
        self.y += h + 14.0;
    }

    /// Room for something of `h`, with the line above.
    pub fn space(&mut self, h: f32) -> Rect {
        if !self.first {
            self.ui.c.fill(rect(self.x, self.y, self.w, 1.0), 0.0, self.ink.line());
        }
        self.first = false;
        let r = rect(self.x, self.y, self.w, h);
        self.y += h;
        r
    }

    /// The names of one option; returns the place of its control, `side` wide.
    pub fn row(&mut self, name: &str, about: &str, side: f32) -> Rect {
        let w = self.w - side - 24.0;
        let more = if about.is_empty() { 0.0 } else { self.ui.c.measure(about, &ABOUT, w).1 + 2.0 };
        let r = self.space((20.0 + more + 24.0).max(54.0));
        let top = r.cy() - (20.0 + more) / 2.0;
        self.ui.c.text(name, rect(r.x, top, w, 20.0), &NAME, self.ink.text, Align::Left, VAlign::Middle);
        if !about.is_empty() {
            self.ui.c.text(about, rect(r.x, top + 21.0, w, more + 4.0), &ABOUT, self.ink.soft(), Align::Left, VAlign::Top);
        }
        rect(r.right() - side, r.cy() - 17.0, side, 34.0)
    }

    pub fn switch(&mut self, name: &str, about: &str, on: bool) -> bool {
        let r = self.row(name, about, 46.0);
        // The whole row answers.
        let b = rect(self.x, r.cy() - 24.0, self.w, 48.0);
        self.ui.switch(ui::id(("switch", name)), b, on, self.ink)
    }

    /// One of several: side by side if they fit, in a list if not.
    pub fn choice(&mut self, name: &str, about: &str, list: &[&str], now: usize) -> Option<usize> {
        let widest = list.iter().map(|o| self.ui.c.measure(o, &Font::ui(12.5).weight(600), 1e3).0).fold(0.0, f32::max) + 26.0;
        let all = widest * list.len() as f32;
        if list.len() <= 4 && all < self.w * 0.62 {
            let r = self.row(name, about, all);
            return self.ui.segmented(ui::id(("choice", name)), r, list, now, self.ink);
        }
        let r = self.row(name, about, (widest + 26.0).min(self.w * 0.6));
        drop_down(self.ui, ui::id(("choice", name)), r, list, now, &self.look)
    }

    pub fn slider(&mut self, name: &str, about: &str, v: f32, text: &str) -> Option<f32> {
        let r = self.row(name, about, 260.0);
        self.ui.c.text(text, rect(r.right() - 60.0, r.y, 60.0, r.h), &Font::ui(13.0), self.ink.soft(), Align::Right, VAlign::Middle);
        self.ui.slider(ui::id(("slider", name)), rect(r.x, r.y, r.w - 62.0, r.h), v, self.ink)
    }

    /// Whole numbers from one to another.
    pub fn number(&mut self, name: &str, about: &str, v: i32, range: (i32, i32), unit: &str) -> Option<i32> {
        let span = (range.1 - range.0) as f32;
        let k = self.slider(name, about, (v - range.0) as f32 / span, &format!("{v}{unit}"))?;
        Some(range.0 + (k * span).round() as i32).filter(|n| *n != v)
    }

    pub fn button(&mut self, name: &str, about: &str, label: &str) -> bool {
        let w = self.ui.button_width(label, "");
        let r = self.row(name, about, w);
        self.ui.button(ui::id(("button", name, label)), r, label, "", Kind::Plain, self.ink)
    }

    /// Colours; `open` keeps which one has its palette out.
    pub fn colors(&mut self, name: &'static str, about: &str, now: &str, auto: Color, open: &mut Option<&'static str>) -> Option<String> {
        let list = swatches();
        let r = self.row(name, about, 12.0 * 30.0);
        let mut mine = *open == Some(name);
        let was = mine;
        let (out, used) = self.ui.swatches(ui::id(("colors", name)), rect(r.x, r.cy() - 15.0, r.w, 30.0), &list, Color::parse(now), auto, &mut mine, self.ink);
        self.y += used - 30.0;
        if mine != was {
            *open = mine.then_some(name);
        }
        out.map(|c| c.map_or(String::new(), |c| c.to_hex()))
    }
}

/// A button that opens its list.
pub fn drop_down(ui: &mut Ui, id: u64, r: Rect, list: &[&str], now: usize, look: &Look) -> Option<usize> {
    let (a, h, b) = ui.pressable(id, r);
    let ink = look.ink;
    ui.c.fill(b, 10.0, ink.text.fade(0.08 + 0.05 * h));
    ui.c.text(list.get(now).unwrap_or(&""), rect(b.x + 13.0, b.y, b.w - 40.0, b.h), &Font::ui(13.0), ink.text, Align::Left, VAlign::Middle);
    ui.c.icon("\u{E70D}", rect(b.right() - 30.0, b.y, 20.0, b.h), 10.0, ink.soft());
    if a.clicked {
        let v = list.iter().enumerate().map(|(i, t)| {
            let pick = move || {
                PICK.with(|p| *p.borrow_mut() = Some((id, i)));
                redraw();
            };
            Entry::check(*t, i == now, pick)
        });
        menu(r, look, v.collect());
    }
    let mine = PICK.with(|p| p.borrow().is_some_and(|p| p.0 == id));
    if mine { PICK.with(|p| p.borrow_mut().take()).map(|p| p.1) } else { None }
}

/// A picture with its rounded corners, or a soft placeholder until it arrives.
pub fn photo(ui: &mut Ui, img: Option<&Image>, r: Rect, radius: f32, glyph: &str, ink: Ink) {
    match img {
        Some(i) => ui.c.cover(i, r, radius, 1.0),
        None => {
            ui.c.fill(r, radius, ink.fill());
            ui.c.icon(glyph, r, 22.0, ink.faint());
        }
    }
}

/// Names that come from files read better without their dashes, codes and hashtags of the web they came from.
pub fn nice(t: &str) -> String {
    if t.contains(' ') || !t.contains(['-', '_', '.']) {
        return t.to_owned();
    }
    const NOISE: [&str; 12] = ["hd", "4k", "8k", "uhd", "live", "wallpaper", "wallpapers", "for", "pc", "desktop", "free", "loop"];
    let spaced = t.replace(['-', '_', '.'], " ");
    let words: Vec<&str> = spaced.split_whitespace().filter(|w| !NOISE.contains(&w.to_lowercase().as_str()) && !(w.len() > 4 && w.chars().all(|c| c.is_ascii_digit()))).collect();
    let s = if words.is_empty() { spaced.trim().to_owned() } else { words.join(" ") };
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

#[test]
fn file_names_read_as_titles() {
    assert_eq!(nice("1655315931-1655315931-mother-nature-lantern-gondola-hd-live-wallpaper-for-pc"), "Mother nature lantern gondola");
    assert_eq!(nice("Mi foto de 2024-05-01"), "Mi foto de 2024-05-01");
    assert_eq!(nice("live-wallpaper-4k"), "live wallpaper 4k".replacen('l', "L", 1));
    assert_eq!(nice("mar"), "mar");
}
