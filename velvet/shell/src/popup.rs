//! Panels that open next to something and go away on their own: menus, previews, the control centre.
use crate::skin::{self, Skin};
use std::cell::RefCell;
use std::rc::Rc;
use velvet_gfx::window::{self, Kind, View, Window};
use velvet_gfx::{Align, Font, Image, Rect, Ui, VAlign, rect, ui};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_DOWN, VK_ESCAPE, VK_RETURN, VK_UP};
use windows::Win32::UI::WindowsAndMessaging::{WA_INACTIVE, WM_ACTIVATE};

/// Room around the panel for its shadow.
pub const MARGIN: f32 = 30.0;

/// What goes inside. `r` is the panel, in window coordinates.
pub trait Panel {
    fn size(&mut self, ui: &mut Ui) -> (f32, f32);
    fn paint(&mut self, ui: &mut Ui, r: Rect, skin: &Skin);
    /// How large the person wants it.
    fn zoom(&self) -> f32 {
        1.0
    }
}

/// Where it opens: next to `anchor` (screen pixels), away from that edge of the screen (0 left, 1 top, 2 right, 3 bottom), or
/// right over it (4).
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub anchor: Rect,
    pub edge: u32,
    pub gap: f32,
}

struct Host {
    panel: Box<dyn Panel>,
    skin: Skin,
    place: Place,
    /// Closes when the person goes elsewhere.
    modal: bool,
}

struct Open {
    name: String,
    win: Rc<Window>,
    edge: u32,
}

thread_local! {
    static OPEN: RefCell<Vec<Open>> = Default::default();
    /// What closed a moment ago because its own button was pressed: that press must not open it again.
    static JUST: RefCell<Option<(String, std::time::Instant)>> = const { RefCell::new(None) };
}

/// Those that stay when the rest close: they go away by their own means.
const STAY: [&str; 5] = ["timer", "toasts", "switch", "osd", "keys"];

/// Screen rectangle of a panel of `w`×`h` logical pixels, with its margin, inside the screen.
fn locate(p: &Place, w: f32, h: f32, screen: Rect, s: f32) -> Rect {
    let (w, h, m, gap) = (w * s, h * s, MARGIN * s, p.gap * s);
    let a = p.anchor;
    let (mut x, mut y) = match p.edge {
        0 => (a.right() + gap, a.cy() - h / 2.0),
        1 => (a.cx() - w / 2.0, a.bottom() + gap),
        2 => (a.x - gap - w, a.cy() - h / 2.0),
        4 => (a.cx() - w / 2.0, a.cy() - h / 2.0),
        _ => (a.cx() - w / 2.0, a.y - gap - h),
    };
    let free = screen.inset(8.0 * s);
    x = x.min(free.right() - w).max(free.x);
    y = y.min(free.bottom() - h).max(free.y);
    rect((x - m).round(), (y - m).round(), (w + 2.0 * m).round(), (h + 2.0 * m).round())
}

impl View for Host {
    fn paint(&mut self, ui: &mut Ui, win: &Window) {
        let (w, h) = self.panel.size(ui);
        let have = win.rect();
        let screen = skin::monitor_at(self.place.anchor.cx(), self.place.anchor.cy()).map(|m| m.work).unwrap_or(have);
        let want = locate(&self.place, w, h, screen, win.scale());
        if (want.w, want.h, want.x, want.y) != (have.w, have.h, have.x, have.y) {
            // The content changed size: this frame still uses the old window, the next one the new.
            win.set_rect(want);
            ui.animate();
        }
        skin::behind(ui, win);
        let r = rect(MARGIN, MARGIN, w, h);
        ui.shapes.push((r.inset(-6.0), 0.0));
        self.panel.paint(ui, r, &self.skin);
        if ui.key(VK_ESCAPE.0) {
            window::timer(0, false, close_all);
        }
    }

    fn message(&mut self, win: &Window, msg: u32, w: WPARAM, l: LPARAM) -> Option<isize> {
        if self.modal && msg == WM_ACTIVATE && (w.0 & 0xFFFF) as u32 == WA_INACTIVE && win.is_shown() {
            let h = win.hwnd.0 as isize;
            let to = l.0;
            window::timer(0, false, move || {
                let (name, ours) = OPEN.with(|o| {
                    let o = o.borrow();
                    let of = |h: isize| o.iter().find(|x| x.win.hwnd.0 as isize == h).map(|x| x.name.clone());
                    (of(h), of(to).is_some())
                });
                // From a menu to the panel it belongs to, or the other way: nothing closes.
                if let Some(n) = name.filter(|_| !ours) {
                    close_all();
                    JUST.with(|j| *j.borrow_mut() = Some((n, std::time::Instant::now())));
                }
            });
        }
        None
    }
}

pub fn is_open(name: &str) -> bool {
    OPEN.with(|o| o.borrow().iter().any(|x| x.name == name))
}

/// Opens it, or closes it if it was already open.
pub fn toggle(name: &str, place: Place, skin: Skin, panel: Box<dyn Panel>) {
    let just = JUST.with(|j| j.borrow_mut().take()).is_some_and(|(n, t)| n == name && t.elapsed().as_millis() < 300);
    if is_open(name) {
        close(name);
    } else if !just {
        // One at a time: the bars never take the focus, so the one before would not notice.
        close_all();
        open(name, place, skin, panel, true);
    }
}

pub fn open(name: &str, place: Place, skin: Skin, mut panel: Box<dyn Panel>, modal: bool) {
    close(name);
    let gpu = crate::gpu();
    let Some(mon) = skin::monitor_at(place.anchor.cx(), place.anchor.cy()) else { return };
    // Measures before the window exists, so it appears with its size.
    let zoom = panel.zoom();
    let scale = mon.scale * zoom;
    let size = velvet_gfx::Canvas::new(&gpu, scale).map(|c| panel.size(&mut Ui::new(c))).unwrap_or((200.0, 100.0));
    let r = locate(&place, size.0, size.1, mon.work, scale);
    let host = Host { panel, skin, place, modal };
    let kind = Kind::Overlay { topmost: true, activate: modal, click_through: false };
    match Window::new(&gpu, "Velvet", kind, r, Box::new(host)) {
        Ok(win) => {
            win.zoom.set(zoom);
            if modal {
                crate::tasks::let_others_come_forward();
            }
            win.show(modal);
            enter(&win, place.edge);
            OPEN.with(|o| o.borrow_mut().push(Open { name: name.into(), win, edge: place.edge }));
        }
        Err(e) => crate::log(&format!("panel {name}: {e}")),
    }
}

/// Towards the edge it comes from.
fn drift(edge: u32) -> (f32, f32) {
    match edge {
        0 => (-10.0, 0.0),
        1 => (0.0, -10.0),
        2 => (10.0, 0.0),
        _ => (0.0, 10.0),
    }
}

fn enter(win: &Window, edge: u32) {
    win.enter(drift(edge), 0.965, 0.24);
}

pub fn close(name: &str) {
    let gone = OPEN.with(|o| {
        let mut o = o.borrow_mut();
        o.iter().position(|x| x.name == name).map(|i| o.remove(i))
    });
    if let Some(g) = gone {
        g.win.leave(drift(g.edge), 0.98, 0.13);
    }
}

pub fn close_all() {
    let names: Vec<String> = OPEN.with(|o| o.borrow().iter().map(|x| x.name.clone()).filter(|n| !STAY.contains(&n.as_str())).collect());
    names.iter().for_each(|n| close(n));
}

pub fn any_open() -> bool {
    OPEN.with(|o| o.borrow().iter().any(|x| !STAY.contains(&x.name.as_str())))
}

pub fn window_of(name: &str) -> Option<Rc<Window>> {
    OPEN.with(|o| o.borrow().iter().find(|x| x.name == name).map(|x| x.win.clone()))
}

pub fn redraw(name: &str) {
    if let Some(w) = window_of(name) {
        w.redraw();
    }
}

pub fn redraw_all() {
    OPEN.with(|o| o.borrow().iter().for_each(|x| x.win.redraw()));
}

// ---------- Menus ----------

pub enum Entry {
    Item { glyph: &'static str, text: String, hint: String, on: bool, run: Rc<dyn Fn()> },
    Title(String, Option<Image>),
    Line,
}

impl Entry {
    pub fn item(glyph: &'static str, text: impl Into<String>, run: impl Fn() + 'static) -> Entry {
        Entry::Item { glyph, text: text.into(), hint: String::new(), on: false, run: Rc::new(run) }
    }
    pub fn check(text: impl Into<String>, on: bool, run: impl Fn() + 'static) -> Entry {
        Entry::Item { glyph: "", text: text.into(), hint: String::new(), on, run: Rc::new(run) }
    }
    pub fn copy(&self) -> Entry {
        match self {
            Entry::Item { glyph, text, hint, on, run } => Entry::Item { glyph, text: text.clone(), hint: hint.clone(), on: *on, run: run.clone() },
            Entry::Title(t, i) => Entry::Title(t.clone(), i.clone()),
            Entry::Line => Entry::Line,
        }
    }
    fn height(&self) -> f32 {
        match self {
            Entry::Item { .. } => 34.0,
            Entry::Title(..) => 32.0,
            Entry::Line => 9.0,
        }
    }
}

pub struct Menu {
    pub entries: Vec<Entry>,
    at: Option<usize>,
    /// The panel it came from, which stays open.
    parent: Option<String>,
}

impl Menu {
    pub fn new(entries: Vec<Entry>) -> Menu {
        Menu { entries, at: None, parent: None }
    }
}

impl Menu {
    /// Room for the icons, if any of them has one.
    fn gutter(&self) -> f32 {
        if self.entries.iter().any(|e| matches!(e, Entry::Item { glyph, on, .. } if *on || !glyph.is_empty()) || matches!(e, Entry::Title(_, Some(_)))) { 40.0 } else { 14.0 }
    }
}

const MENU_FONT: Font = Font::ui(13.0);

impl Panel for Menu {
    fn size(&mut self, ui: &mut Ui) -> (f32, f32) {
        let w = self
            .entries
            .iter()
            .map(|e| match e {
                Entry::Item { text, hint, .. } => {
                    ui.c.measure(text, &MENU_FONT, 1e4).0 + if hint.is_empty() { 0.0 } else { ui.c.measure(hint, &MENU_FONT, 1e4).0 + 24.0 }
                }
                Entry::Title(t, _) => ui.c.measure(t, &MENU_FONT.weight(600), 1e4).0,
                Entry::Line => 0.0,
            })
            .fold(110.0, f32::max);
        ((w + 26.0 + self.gutter()).min(420.0), self.entries.iter().map(Entry::height).sum::<f32>() + 12.0)
    }

    fn paint(&mut self, ui: &mut Ui, r: Rect, skin: &Skin) {
        let ink = skin.ink(&mut ui.c, r, 14.0);
        let mut run: Option<Rc<dyn Fn()>> = None;
        let items: Vec<usize> = (0..self.entries.len()).filter(|i| matches!(self.entries[*i], Entry::Item { .. })).collect();
        if !items.is_empty() && (ui.key(VK_DOWN.0) || ui.key(VK_UP.0)) {
            let i = self.at.and_then(|a| items.iter().position(|x| *x == a));
            let n = items.len();
            self.at = Some(items[match (i, ui.key(VK_DOWN.0)) {
                (None, true) => 0,
                (None, false) => n - 1,
                (Some(i), true) => (i + 1) % n,
                (Some(i), false) => (i + n - 1) % n,
            }]);
        }
        let gutter = self.gutter() - 2.0;
        let mut b = r.inset(6.0);
        for (i, e) in self.entries.iter().enumerate() {
            let l = b.cut_top(e.height());
            match e {
                Entry::Line => ui.c.fill(rect(l.x + 6.0, l.cy() - 0.5, l.w - 12.0, 1.0), 0.0, ink.line()),
                Entry::Title(t, img) => {
                    if let Some(img) = img {
                        ui.c.image(img, rect(l.x + 9.0, l.cy() - 9.0, 18.0, 18.0), 1.0);
                    }
                    ui.c.text(t, rect(l.x + if img.is_some() { 38.0 } else { 10.0 }, l.y, l.w - 48.0, l.h), &MENU_FONT.weight(600), ink.text, Align::Left, VAlign::Middle);
                }
                Entry::Item { glyph, text, hint, on, run: f } => {
                    let (a, h, l) = ui.pressable(ui::id(("menu", i)), l);
                    if a.hover {
                        self.at = Some(i);
                    }
                    let h = h.max((self.at == Some(i)) as u8 as f32);
                    ui.c.fill(l, 8.0, ink.text.fade(0.11 * h));
                    let g = if *on { "\u{E73E}" } else { glyph };
                    ui.c.icon(g, rect(l.x + 9.0, l.y, 18.0, l.h), 14.0, if *on { ink.accent } else { ink.text.fade(0.85) });
                    ui.c.text(text, rect(l.x + gutter, l.y, l.w - gutter - 10.0, l.h), &MENU_FONT, ink.text, Align::Left, VAlign::Middle);
                    ui.c.text(hint, rect(l.x, l.y, l.w - 12.0, l.h), &MENU_FONT, ink.faint(), Align::Right, VAlign::Middle);
                    if a.clicked || (self.at == Some(i) && ui.key(VK_RETURN.0)) {
                        run = Some(f.clone());
                    }
                }
            }
        }
        if ui.mouse.is_none_or(|(x, y)| !r.contains(x, y)) && ui.keys.is_empty() && ui.mouse.is_some() {
            self.at = None;
        }
        if let Some(f) = run {
            let parent = self.parent.clone();
            window::timer(0, false, move || {
                match parent.as_ref().and_then(|p| window_of(p)) {
                    Some(w) => {
                        window::front(w.hwnd);
                        close("menu");
                    }
                    None => close_all(),
                }
                f();
            });
        }
    }
}

pub fn menu(place: Place, skin: Skin, entries: Vec<Entry>) {
    close_all();
    open("menu", place, skin, Box::new(Menu::new(entries)), true);
}

/// A menu of something inside a panel, which stays open below it.
pub fn submenu(parent: &str, place: Place, skin: Skin, entries: Vec<Entry>) {
    open("menu", place, skin, Box::new(Menu { parent: Some(parent.into()), ..Menu::new(entries) }), true);
}

/// A small label over something hovered.
pub struct Label(pub String);

impl Panel for Label {
    fn size(&mut self, ui: &mut Ui) -> (f32, f32) {
        let (w, h) = ui.c.measure(&self.0, &Font::ui(12.5).wrap(), 320.0);
        (w + 25.0, h + 15.0)
    }
    fn paint(&mut self, ui: &mut Ui, r: Rect, skin: &Skin) {
        let ink = skin.panel(&mut ui.c, r, 10.0);
        ui.c.text(&self.0, r.pad(12.0, 0.0), &Font::ui(12.5).wrap(), ink, Align::Center, VAlign::Middle);
    }
}

/// Draws a panel without a window, for reviewing it.
pub fn preview(ui: &mut Ui, panel: &mut dyn Panel, skin: &Skin, x: f32, y: f32) -> Rect {
    let (w, h) = panel.size(ui);
    let r = rect(x, y, w, h);
    panel.paint(ui, r, skin);
    r
}


#[test]
fn panels_stay_on_the_screen() {
    let p = Place { anchor: rect(1880.0, 1032.0, 40.0, 48.0), edge: 3, gap: 8.0 };
    let r = locate(&p, 300.0, 200.0, rect(0.0, 0.0, 1920.0, 1080.0), 1.25);
    let inner = r.inset(MARGIN * 1.25);
    assert!(inner.right() <= 1911.0 && inner.bottom() <= 1023.0, "{inner:?}");
}
