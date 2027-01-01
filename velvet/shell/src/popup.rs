//! Panels that open next to something and go away on their own: menus, previews, the control centre.
use crate::skin::{self, Skin};
use std::cell::RefCell;
use std::rc::Rc;
use velvet_gfx::window::{self, Kind, View, Window};
use velvet_gfx::controls::Ink;
use velvet_gfx::{Align, Color, Font, GlassStyle, Image, Rect, Ui, VAlign, rect, ui};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_DOWN, VK_ESCAPE, VK_RETURN, VK_UP};
use windows::Win32::UI::WindowsAndMessaging::{WA_INACTIVE, WM_ACTIVATE};

/// Room around the panel for its shadow.
pub const MARGIN: f32 = 30.0;

/// The blur under loose pieces reaches further.
const REACH: f32 = 104.0;
/// How far out of focus it puts what is behind.
pub const VEIL: f32 = 12.0;

fn margin(p: &dyn Panel) -> f32 {
    if p.veil() { REACH } else { MARGIN }
}

/// What goes inside. `r` is the panel, in window coordinates.
pub trait Panel {
    fn size(&mut self, ui: &mut Ui) -> (f32, f32);
    fn paint(&mut self, ui: &mut Ui, r: Rect, skin: &Skin);
    /// How large the person wants it.
    fn zoom(&self) -> f32 {
        1.0
    }
    /// Loose pieces over a blur without edges.
    fn veil(&self) -> bool {
        false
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
pub(crate) fn locate(p: &Place, w: f32, h: f32, screen: Rect, s: f32, margin: f32) -> Rect {
    let (w, h, m, gap) = (w * s, h * s, margin * s, p.gap * s);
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
        let want = locate(&self.place, w, h, screen, win.scale(), margin(&*self.panel));
        if (want.w, want.h, want.x, want.y) != (have.w, have.h, have.x, have.y) {
            // The content changed size: this frame still uses the old window, the next one the new.
            win.set_rect(want);
            ui.animate();
        }
        skin::behind(ui, win);
        let m = margin(&*self.panel);
        let r = rect(m, m, w, h);
        // All that is drawn: the window is cut out with this. A click around the panel is a click outside of it.
        let all = around(r, m, self.place.edge, self.place.gap);
        ui.shapes.push((all, 0.0));
        let out = ui.area(ui::id("around"), all);
        if self.modal && (out.clicked || out.right) && ui.mouse.is_some_and(|(x, y)| !r.contains(x, y)) {
            let h = win.hwnd.0 as isize;
            window::timer(0, false, move || if window_of("menu").is_some_and(|w| w.hwnd.0 as isize == h) { close("menu") } else { close_all() });
        }
        if self.panel.veil() {
            veil(ui, all, self.place.edge);
        }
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
    let r = locate(&place, size.0, size.1, mon.work, scale, margin(&*panel));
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

/// A panel and `m` around it, but it never climbs on the bar it opens from.
fn around(r: Rect, m: f32, edge: u32, gap: f32) -> Rect {
    let mut out = [m; 4];
    if edge < 4 {
        out[edge as usize] = gap.clamp(0.0, m);
    }
    rect(r.x - out[0], r.y - out[1], r.w + out[0] + out[2], r.h + out[1] + out[3])
}

/// Puts what is there out of focus, little by little from its edges.
fn veil(ui: &mut Ui, r: Rect, edge: u32) {
    let mut fade = [150.0; 4];
    if edge < 4 {
        fade[edge as usize] = 46.0;
    }
    ui.c.glass(r, 0.0, &GlassStyle { veil: fade, frost: VEIL, dim: 0.0, shadow: (0.0, 1.0, 0.0), ..GlassStyle::REGULAR });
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

#[derive(Clone)]
pub enum Entry {
    Item { glyph: &'static str, text: String, hint: String, on: bool, run: Rc<dyn Fn()> },
    /// Unfolds below itself what the function gives, which is asked again each time it is drawn.
    Fold { glyph: &'static str, text: String, list: Rc<dyn Fn() -> Vec<Entry>> },
    Cards(Rc<Cards>),
    Title(String, Option<Image>),
    /// Only to be read.
    Note(String),
    Line,
}

/// Pictures that slide sideways to choose one. The menu stays open.
pub struct Cards {
    /// Key and name.
    pub list: Vec<(String, String)>,
    pub picture: Box<dyn Fn(&mut Ui, &str) -> Option<Image>>,
    pub on: Box<dyn Fn(&str) -> bool>,
    pub pick: Box<dyn Fn(&str)>,
}

impl Entry {
    pub fn item(glyph: &'static str, text: impl Into<String>, run: impl Fn() + 'static) -> Entry {
        Entry::Item { glyph, text: text.into(), hint: String::new(), on: false, run: Rc::new(run) }
    }
    pub fn check(text: impl Into<String>, on: bool, run: impl Fn() + 'static) -> Entry {
        Entry::Item { glyph: "", text: text.into(), hint: String::new(), on, run: Rc::new(run) }
    }
    pub fn fold(glyph: &'static str, text: impl Into<String>, list: impl Fn() -> Vec<Entry> + 'static) -> Entry {
        Entry::Fold { glyph, text: text.into(), list: Rc::new(list) }
    }
    pub fn copy(&self) -> Entry {
        self.clone()
    }
    fn height(&self) -> f32 {
        match self {
            Entry::Item { .. } | Entry::Fold { .. } | Entry::Note(_) => 34.0,
            Entry::Cards(_) => CARD.1 + 36.0,
            Entry::Title(..) => 32.0,
            Entry::Line => 9.0,
        }
    }
    fn can(&self) -> bool {
        matches!(self, Entry::Item { .. } | Entry::Fold { .. })
    }
}

const CARD: (f32, f32) = (136.0, 77.0);
const BETWEEN: f32 = 10.0;

/// A line of the menu as it is now.
struct Row {
    entry: Entry,
    /// Where it hangs from: the texts that were unfolded to get to it, and its own number.
    path: String,
    deep: usize,
    /// 0..1, while it unfolds.
    seen: f32,
}

pub struct Menu {
    pub entries: Vec<Entry>,
    at: Option<usize>,
    /// The panel it came from, which stays open.
    parent: Option<String>,
    rows: Vec<Row>,
    /// What is unfolded: one on each level.
    open: Vec<String>,
    /// How far the pictures have slid, and where they were when they were taken.
    slide: f32,
    from: Option<f32>,
    scroll: velvet_gfx::controls::Scroll,
    /// 0: as wide as its texts.
    wide: f32,
    /// As tall as it can be.
    most: f32,
}

impl Menu {
    pub fn new(entries: Vec<Entry>) -> Menu {
        Menu { entries, at: None, parent: None, rows: vec![], open: vec![], slide: -1.0, from: None, scroll: Default::default(), wide: 0.0, most: 1e5 }
    }

    /// Always that wide, and never taller than that.
    pub fn sized(self, wide: f32, most: f32) -> Menu {
        Menu { wide, most, ..self }
    }

    /// Room for the icons, if any of them has one.
    fn gutter(&self) -> f32 {
        if self.entries.iter().any(|e| matches!(e, Entry::Item { glyph, on, .. } if *on || !glyph.is_empty()) || matches!(e, Entry::Title(_, Some(_)) | Entry::Fold { .. })) { 40.0 } else { 14.0 }
    }

    /// Unfolds it, or folds it if it was.
    pub fn unfold(&mut self, deep: usize, text: &str) {
        let same = self.open.get(deep).is_some_and(|o| o == text);
        self.open.truncate(deep);
        if !same {
            self.open.push(text.into());
        }
        (self.slide, self.from) = (-1.0, None);
    }

    fn lay(&self, ui: &mut Ui, list: &[Entry], path: &str, deep: usize, seen: f32, out: &mut Vec<Row>) {
        for (i, e) in list.iter().enumerate() {
            out.push(Row { entry: e.clone(), path: format!("{path}/{i}"), deep, seen });
            if let Entry::Fold { text, list, .. } = e {
                let inner = format!("{path}/{text}");
                let on = self.open.get(deep).is_some_and(|o| o == text);
                let k = ui.spring(ui::id(("fold", &inner)), on as u8 as f32, 0.26, 1.0).clamp(0.0, 1.0);
                if on || k > 0.01 {
                    self.lay(ui, &list(), &inner, deep + 1, seen * k, out);
                }
            }
        }
    }

    fn cards(&mut self, ui: &mut Ui, c: &Cards, r: Rect, ink: Ink) {
        let step = CARD.0 + BETWEEN;
        let most = (c.list.len() as f32 * step - BETWEEN - r.w).max(0.0);
        if self.slide < 0.0 {
            // The one in use, in the middle.
            let n = c.list.iter().position(|l| (c.on)(&l.0)).unwrap_or(0);
            self.slide = (n as f32 * step - (r.w - CARD.0) / 2.0).clamp(0.0, most);
            ui.keep(ui::id("slide"), self.slide);
        }
        let ground = ui.area(ui::id("slide ground"), r);
        let over = ui.mouse.is_some_and(|(x, y)| r.contains(x, y));
        if over && ui.wheel != 0.0 {
            self.slide -= ui.wheel * step;
            ui.wheel = 0.0;
        }
        let mut held = ground.held;
        let mut pick = None;
        let x0 = ui.spring_value(ui::id("slide")).unwrap_or(self.slide);
        ui.clip(r);
        for (n, (key, name)) in c.list.iter().enumerate() {
            let b = rect(r.x + n as f32 * step - x0, r.y + 4.0, CARD.0, CARD.1);
            if b.right() < r.x - step || b.x > r.right() + step {
                continue;
            }
            let a = ui.area(ui::id(("card", key)), Rect { h: b.h + 24.0, ..b });
            held |= a.held;
            let h = ui.on(ui::id(("card in", key)), a.hover);
            let on = ui.on(ui::id(("card on", key)), (c.on)(key));
            ui.c.fill(b, 11.0, ink.text.fade(0.10));
            if let Some(p) = (c.picture)(ui, key) {
                let k = ui.spring_from(ui::id(("card born", key)), 0.0, 1.0, 0.3, 1.0);
                ui.c.cover(&p, b, 11.0, k);
            }
            ui.c.stroke(b, 11.0, 1.0, ink.text.fade(0.14 + 0.3 * h));
            ui.c.stroke(b.inset(-1.0), 12.0, 2.5, ink.accent.fade(on));
            if on > 0.02 {
                ui.c.circle(b.right() - 15.0, b.y + 15.0, 9.0 * on, ink.accent);
                ui.c.icon("\u{E73E}", rect(b.right() - 24.0, b.y + 6.0, 18.0, 18.0), 9.0, ink.accent.ink().fade(on));
            }
            ui.c.text(name, rect(b.x, b.bottom() + 4.0, b.w, 18.0), &Font::ui(11.5).weight(if on > 0.5 { 620 } else { 480 }), ink.text, Align::Center, VAlign::Middle);
            if a.clicked {
                pick = Some(key.clone());
            }
        }
        ui.unclip();
        // Taken with the pointer it follows it, and a drag is not a choice.
        let mut dragged = false;
        if let Some((mx, _)) = ui.mouse {
            let by = mx - ui.press.0;
            match self.from {
                Some(f) => {
                    dragged = by.abs() > 6.0;
                    if held && dragged {
                        self.slide = f - by;
                    }
                }
                None if held => self.from = Some(self.slide),
                _ => {}
            }
        }
        if !held {
            self.from = None;
        }
        self.slide = self.slide.clamp(0.0, most);
        if held && dragged {
            ui.keep(ui::id("slide"), self.slide);
            ui.animate();
        }
        // Arrows at the ends while there is more on that side.
        for (i, (g, more)) in [("\u{E76B}", self.slide > 1.0), ("\u{E76C}", self.slide < most - 1.0)].into_iter().enumerate() {
            let k = ui.on(ui::id(("slide arrow", i)), more && over);
            if k < 0.02 {
                continue;
            }
            let b = rect(if i == 0 { r.x + 4.0 } else { r.right() - 30.0 }, r.y + 4.0 + CARD.1 / 2.0 - 13.0, 26.0, 26.0);
            let (a, h, z) = ui.pressable(ui::id(("slide go", i)), b);
            ui.c.circle(z.cx(), z.cy(), z.w / 2.0, Color::hex(0x1B1C20).a((0.62 + 0.2 * h) * k));
            ui.c.icon(g, z, 10.0, Color::WHITE.fade(k));
            if a.clicked {
                self.slide = (self.slide + if i == 0 { -2.0 } else { 2.0 } * step).clamp(0.0, most);
                pick = None;
            }
        }
        ui.spring(ui::id("slide"), self.slide, 0.3, 1.0);
        if let Some(k) = pick.filter(|_| !dragged) {
            (c.pick)(&k);
            ui.animate();
        }
    }
}

const MENU_FONT: Font = Font::ui(13.0);

impl Panel for Menu {
    fn size(&mut self, ui: &mut Ui) -> (f32, f32) {
        let mut rows = vec![];
        self.lay(ui, &self.entries, "", 0, 1.0, &mut rows);
        self.rows = rows;
        let w = self
            .rows
            .iter()
            .map(|r| match &r.entry {
                Entry::Item { text, hint, .. } => {
                    ui.c.measure(text, &MENU_FONT, 1e4).0 + if hint.is_empty() { 0.0 } else { ui.c.measure(hint, &MENU_FONT, 1e4).0 + 24.0 }
                }
                Entry::Fold { text, .. } | Entry::Note(text) => ui.c.measure(text, &MENU_FONT, 1e4).0 + 30.0,
                Entry::Title(t, _) => ui.c.measure(t, &MENU_FONT.weight(600), 1e4).0,
                Entry::Cards(_) | Entry::Line => 0.0,
            })
            .fold(110.0, f32::max);
        let w = if self.wide > 0.0 { self.wide } else { (w + 26.0 + self.gutter()).min(420.0) };
        (w, (self.rows.iter().map(|r| r.entry.height() * r.seen).sum::<f32>() + 12.0).min(self.most).round())
    }

    fn paint(&mut self, ui: &mut Ui, r: Rect, skin: &Skin) {
        let ink = skin.ink(&mut ui.c, r, 14.0);
        let mut run: Option<Rc<dyn Fn()>> = None;
        let mut fold = None;
        let rows = std::mem::take(&mut self.rows);
        let items: Vec<usize> = (0..rows.len()).filter(|i| rows[*i].entry.can()).collect();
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
        let view = r.inset(6.0);
        let all: f32 = rows.iter().map(|r| r.entry.height() * r.seen).sum();
        let id = ui::id("menu list");
        let mut y = view.y - ui.scrolled(id, &self.scroll);
        // What is unfolded grows with the panel, which cuts it.
        ui.clip(r.inset(1.0));
        for (i, row) in rows.iter().enumerate() {
            let h = row.entry.height();
            let l = rect(view.x, y, view.w, h);
            y += h * row.seen;
            if l.bottom() < r.y || l.y > r.bottom() {
                continue;
            }
            let part = row.seen < 0.999;
            if part {
                ui.clip(Rect { h: h * row.seen, ..l });
                ui.c.layer(None, row.seen);
            }
            let l = Rect { x: l.x + row.deep as f32 * 12.0, w: l.w - row.deep as f32 * 12.0, ..l };
            match &row.entry {
                Entry::Line => ui.c.fill(rect(l.x + 6.0, l.cy() - 0.5, l.w - 12.0, 1.0), 0.0, ink.line()),
                Entry::Note(t) => ui.c.text(t, rect(l.x + gutter, l.y, l.w - gutter, l.h), &MENU_FONT, ink.soft(), Align::Left, VAlign::Middle),
                Entry::Cards(c) => self.cards(ui, c, Rect { x: view.x + 4.0, w: view.w - 8.0, ..l }, ink),
                Entry::Title(t, img) => {
                    if let Some(img) = img {
                        ui.c.image(img, rect(l.x + 9.0, l.cy() - 9.0, 18.0, 18.0), 1.0);
                    }
                    ui.c.text(t, rect(l.x + if img.is_some() { 38.0 } else { 10.0 }, l.y, l.w - 48.0, l.h), &MENU_FONT.weight(600), ink.text, Align::Left, VAlign::Middle);
                }
                Entry::Item { glyph, text, .. } | Entry::Fold { glyph, text, .. } => {
                    let (a, h, l) = ui.pressable(ui::id(("menu", &row.path)), l);
                    if a.hover {
                        self.at = Some(i);
                    }
                    let h = h.max((self.at == Some(i)) as u8 as f32);
                    ui.c.fill(l, 8.0, ink.text.fade(0.11 * h));
                    let on = matches!(row.entry, Entry::Item { on: true, .. });
                    ui.c.icon(if on { "\u{E73E}" } else { glyph }, rect(l.x + 9.0, l.y, 18.0, l.h), 14.0, if on { ink.accent } else { ink.text.fade(0.85) });
                    ui.c.text(text, rect(l.x + gutter, l.y, l.w - gutter - 10.0, l.h), &MENU_FONT, ink.text, Align::Left, VAlign::Middle);
                    let go = a.clicked || (self.at == Some(i) && ui.key(VK_RETURN.0));
                    match &row.entry {
                        Entry::Item { hint, run: f, .. } => {
                            ui.c.text(hint, rect(l.x, l.y, l.w - 12.0, l.h), &MENU_FONT, ink.faint(), Align::Right, VAlign::Middle);
                            if go {
                                run = Some(f.clone());
                            }
                        }
                        _ => {
                            let open = self.open.get(row.deep).is_some_and(|o| o == text);
                            ui.c.icon(if open { "\u{E70E}" } else { "\u{E70D}" }, rect(l.right() - 30.0, l.y, 22.0, l.h), 9.0, ink.soft());
                            if go {
                                fold = Some((row.deep, text.clone()));
                            }
                        }
                    }
                }
            }
            if part {
                ui.c.unlayer();
                ui.unclip();
            }
        }
        ui.unclip();
        if all > view.h + 1.0 {
            ui.scroll(id, view, all, &mut self.scroll, ink);
        } else {
            self.scroll.to = 0.0;
        }
        if let Some((deep, text)) = fold {
            self.unfold(deep, &text);
            ui.animate();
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
    show_menu(place, skin, Menu::new(entries));
}

pub fn show_menu(place: Place, skin: Skin, m: Menu) {
    close_all();
    open("menu", place, skin, Box::new(m), true);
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
    if panel.veil() {
        veil(ui, around(r, REACH, 1, 8.0), 1);
    }
    panel.paint(ui, r, skin);
    r
}


#[test]
fn panels_stay_on_the_screen() {
    let p = Place { anchor: rect(1880.0, 1032.0, 40.0, 48.0), edge: 3, gap: 8.0 };
    let r = locate(&p, 300.0, 200.0, rect(0.0, 0.0, 1920.0, 1080.0), 1.25, MARGIN);
    let inner = r.inset(MARGIN * 1.25);
    assert!(inner.right() <= 1911.0 && inner.bottom() <= 1023.0, "{inner:?}");
}
