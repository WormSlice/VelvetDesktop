//! Alt+Tab: the open windows as cards, icons or a list. The hook keeps the count; the panel only shows it.
use super::*;
use crate::{apps, preview, tasks};
use std::rc::Rc;
use velvet_gfx::{Align, Color, Font, Image, VAlign, ui};

static ACTIVE: AtomicBool = AtomicBool::new(false);

#[derive(Clone)]
struct Item {
    h: isize,
    title: String,
    app: String,
    icon: Option<Image>,
}

thread_local! {
    static STATE: RefCell<Option<(Rc<Vec<Item>>, usize)>> = const { RefCell::new(None) };
}

/// Inside the hook.
pub fn key(vk: VIRTUAL_KEY, press: bool, alt: bool, on: bool) -> bool {
    if !ACTIVE.load(Relaxed) {
        if !(on && press && alt && vk == VK_TAB) || down(VK_CONTROL) {
            return false;
        }
        ACTIVE.store(true, Relaxed);
        // Or letting Alt go would open the menu of the program.
        keys::mask();
        let back = down(VK_SHIFT);
        post(move || open(back));
        return true;
    }
    let step = |n: i32| {
        if press {
            post(move || go(n));
        }
        true
    };
    match vk {
        VK_TAB => step(if down(VK_SHIFT) { -1 } else { 1 }),
        VK_RIGHT | VK_DOWN => step(1),
        VK_LEFT | VK_UP => step(-1),
        VK_ESCAPE | VK_RETURN => {
            if press && ACTIVE.swap(false, Relaxed) {
                let yes = vk == VK_RETURN;
                post(move || end(yes));
            }
            true
        }
        VK_MENU | VK_LMENU | VK_RMENU if !press => {
            ACTIVE.store(false, Relaxed);
            post(|| end(true));
            false
        }
        _ => false,
    }
}

/// Alt may go up where we do not hear it, over a program that runs as administrator.
pub fn check() {
    if ACTIVE.load(Relaxed) && !down(VK_MENU) && ACTIVE.swap(false, Relaxed) {
        post(|| end(true));
    }
}

/// The one after `at`, `by` places away, going round.
fn next(at: usize, by: i32, n: usize) -> usize {
    (at as i32 + by).rem_euclid(n.max(1) as i32) as usize
}

fn open(back: bool) {
    let all = tasks::all();
    let items: Vec<Item> = wins::all()
        .into_iter()
        .filter_map(|h| {
            let h = h.0 as isize;
            let t = all.iter().find(|t| t.windows.iter().any(|w| w.hwnd == h))?;
            let title = t.windows.iter().find(|w| w.hwnd == h)?.title.clone();
            Some(Item { h, title: if title.is_empty() { t.name.clone() } else { title }, app: t.name.clone(), icon: apps::icon(&t.icon) })
        })
        .collect();
    if items.is_empty() {
        return;
    }
    let front = unsafe { GetForegroundWindow() }.0 as isize == items[0].h;
    let at = next(0, if back { -1 } else { front as i32 }, items.len());
    STATE.with(|s| *s.borrow_mut() = Some((Rc::new(items), at)));
    // A quick tap changes window without showing anything.
    window::timer(90, false, || {
        let Some(m) = cfg(mods::SWITCHER) else { return };
        let Some(list) = STATE.with(|s| s.borrow().as_ref().map(|s| s.0.clone())) else { return };
        if m.theme() != "Iconos" {
            preview::shoot_all(list.iter().take(18).map(|i| i.h).collect(), (440.0, 260.0), || ());
        }
        on_screen("switch", 4, Skin::of_panel(&m), Box::new(Switch { theme: m.theme().into(), list, at: 0, live: true, mouse: None }), false);
    });
}

fn go(by: i32) {
    STATE.with(|s| {
        if let Some((l, at)) = s.borrow_mut().as_mut() {
            *at = next(*at, by, l.len());
        }
    });
    popup::redraw("switch");
}

fn end(yes: bool) {
    let was = STATE.with(|s| s.borrow_mut().take());
    popup::close("switch");
    if let Some(i) = was.filter(|_| yes).and_then(|(l, at)| l.get(at).cloned()) {
        tasks::activate(i.h);
    }
}

pub struct Switch {
    theme: String,
    list: Rc<Vec<Item>>,
    at: usize,
    live: bool,
    /// Where the pointer was: it chooses only when it moves, or the keys would have no say.
    mouse: Option<(f32, f32)>,
}

const CARD: (f32, f32) = (232.0, 178.0);

impl Switch {
    pub fn sample(m: &Mod) -> Switch {
        let i = |h, title: &str, app: &str| Item { h, title: title.into(), app: app.into(), icon: None };
        let list = vec![i(-1, "Presupuesto 2027", "Hojas"), i(-2, "Vacaciones en la playa", "Fotos"), i(-3, "Lista de la compra", "Notas"), i(-4, "Música para trabajar", "Música"), i(-5, "Documentos", "Archivos")];
        Switch { theme: m.theme().into(), list: Rc::new(list), at: 1, live: false, mouse: None }
    }

    fn cap(&self) -> usize {
        match self.theme.as_str() {
            "Iconos" => 12,
            "Lista" => 11,
            _ => 15,
        }
    }

    /// The windows of this page, and the place of the first.
    fn page(&self) -> (usize, usize) {
        let from = self.at / self.cap() * self.cap();
        (from, (self.list.len() - from).min(self.cap()))
    }

    fn icon(ui: &Ui, i: &Item, r: Rect, ink: Color) {
        match &i.icon {
            Some(p) => ui.c.image(p, r, 1.0),
            None => {
                ui.c.fill(r, r.w * 0.24, ink.fade(0.16));
                ui.c.text(&i.app.chars().take(1).collect::<String>(), r, &Font::ui(r.h * 0.5).weight(650), ink, Align::Center, VAlign::Middle);
            }
        }
    }

    fn picture(&self, ui: &mut Ui, i: &Item, r: Rect, ink: Color) {
        match preview::shot(i.h) {
            Some(p) => {
                let f = r.fit(p.w, p.h);
                ui.c.shadow(f, 7.0, 9.0, 3.0, Color::BLACK.a(0.28));
                ui.c.cover(&p, f, 7.0, 1.0);
            }
            None if self.live => {
                ui.c.fill(r, 8.0, ink.fade(0.06));
                Self::icon(ui, i, r.center(48.0, 48.0), ink);
            }
            // Invented content.
            None => {
                let hue = Color::hex([0xE9C46A, 0x7FB7BE, 0xD98E73, 0x8FA998, 0xB7A6C9][(-i.h - 1) as usize % 5]);
                ui.c.fill(r, 8.0, hue);
                ui.c.fill(rect(r.x, r.y, r.w, 15.0), 0.0, hue.mix(Color::BLACK, 0.22));
                for k in 0..4 {
                    ui.c.fill(rect(r.x + 14.0, r.y + 30.0 + k as f32 * 17.0, r.w * [0.5, 0.75, 0.62, 0.36][k], 7.0), 3.5, Color::WHITE.a(0.6));
                }
            }
        }
    }
}

impl Panel for Switch {
    fn size(&mut self, _: &mut Ui) -> (f32, f32) {
        if self.live && let Some((l, at)) = STATE.with(|s| s.borrow().clone()) {
            (self.list, self.at) = (l, at);
        }
        let n = self.page().1;
        match self.theme.as_str() {
            "Iconos" => ((n as f32 * 92.0 + 28.0).max(320.0), 150.0),
            "Lista" => (760.0, (n as f32 * 46.0 + 24.0).max(300.0)),
            _ => (n.min(5) as f32 * CARD.0 + 24.0, n.div_ceil(5) as f32 * CARD.1 + 24.0),
        }
    }

    fn paint(&mut self, ui: &mut Ui, r: Rect, skin: &Skin) {
        let ink = skin.ink(&mut ui.c, r, 26.0);
        let b = r.inset(12.0);
        let (from, n) = self.page();
        let awake = self.mouse.zip(ui.mouse).is_some_and(|(a, b)| a != b);
        self.mouse = ui.mouse;
        let list = self.list.clone();
        let (mut over, mut chosen) = (None, None);
        for k in 0..n {
            let (i, it) = (from + k, &list[from + k]);
            let on = i == self.at;
            let c = match self.theme.as_str() {
                "Iconos" => rect(b.cx() - n as f32 * 46.0 + k as f32 * 92.0, b.y, 92.0, 88.0),
                "Lista" => rect(b.x, b.y + k as f32 * 46.0, 360.0, 46.0),
                _ => rect(b.x + (k % 5) as f32 * CARD.0, b.y + (k / 5) as f32 * CARD.1, CARD.0, CARD.1),
            };
            let (a, h, _) = ui.pressable(ui::id(("sw", it.h)), c);
            let t = ui.on(ui::id(("sw-on", it.h)), on);
            if a.hover && awake {
                over = Some(i);
            }
            if a.clicked {
                chosen = Some(i);
            }
            match self.theme.as_str() {
                "Iconos" => {
                    ui.c.fill(c.inset(4.0), 18.0, ink.text.fade(0.15 * t + 0.05 * h));
                    let s = 56.0 + 6.0 * t;
                    Self::icon(ui, it, c.center(s, s), ink.text);
                }
                "Lista" => {
                    ui.c.fill(c.pad(0.0, 2.0), 12.0, ink.text.fade(0.05 * h).mix(ink.accent, t));
                    let col = if t > 0.5 { ink.accent.ink() } else { ink.text };
                    Self::icon(ui, it, rect(c.x + 10.0, c.cy() - 13.0, 26.0, 26.0), col);
                    ui.c.text(&it.title, rect(c.x + 48.0, c.y + 6.0, c.w - 60.0, 18.0), &Font::ui(13.5).weight(600), col, Align::Left, VAlign::Middle);
                    ui.c.text(&it.app, rect(c.x + 48.0, c.y + 23.0, c.w - 60.0, 16.0), &Font::ui(11.5), col.fade(0.7), Align::Left, VAlign::Middle);
                }
                _ => {
                    let f = c.inset(4.0);
                    ui.c.fill(f, 16.0, ink.text.fade(0.05 * h + 0.12 * t));
                    ui.c.stroke(f.inset(1.0), 15.0, 2.0, ink.accent.fade(t));
                    Self::icon(ui, it, rect(f.x + 12.0, f.y + 11.0, 20.0, 20.0), ink.text);
                    ui.c.text(&it.title, rect(f.x + 40.0, f.y + 10.0, f.w - 52.0, 22.0), &Font::ui(12.5).weight(600), ink.text, Align::Left, VAlign::Middle);
                    self.picture(ui, it, rect(f.x + 12.0, f.y + 40.0, f.w - 24.0, f.h - 52.0), ink.text);
                }
            }
        }
        let now = &list[self.at.min(list.len() - 1)];
        match self.theme.as_str() {
            "Iconos" => ui.c.text(&now.title, rect(b.x + 10.0, b.bottom() - 32.0, b.w - 20.0, 24.0), &Font::ui(14.5).weight(600), ink.text, Align::Center, VAlign::Middle),
            "Lista" => self.picture(ui, now, rect(b.x + 380.0, b.y + 8.0, b.w - 388.0, b.h - 16.0), ink.text),
            _ => {}
        }
        if let Some(i) = over.or(chosen).filter(|_| self.live) {
            if STATE.with(|s| s.borrow_mut().as_mut().is_some_and(|s| std::mem::replace(&mut s.1, i) != i)) {
                ui.animate();
            }
        }
        if chosen.is_some() && self.live && ACTIVE.swap(false, Relaxed) {
            window::timer(0, false, || end(true));
        }
    }
}

#[test]
fn the_switcher_goes_round() {
    assert_eq!((next(0, 1, 3), next(2, 1, 3), next(0, -1, 3), next(0, 1, 1)), (1, 0, 2, 0));
}
