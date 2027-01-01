//! The notices of other programs as cards of ours, at the bottom right.
use super::*;
use crate::apps;
use crate::sys::notes::{self, Note};
use velvet_gfx::{Align, Color, Font, Image, VAlign, ui};

#[derive(Clone)]
struct Card {
    n: u64,
    app: String,
    id: String,
    title: String,
    body: String,
    icon: Option<Image>,
}

const MOST: usize = 4;
const LIFE: u64 = 6500;

thread_local! {
    static LIST: RefCell<Vec<Card>> = const { RefCell::new(vec![]) };
    static COUNT: Cell<u64> = const { Cell::new(0) };
}

pub fn apply(on: bool) {
    notes::listen("avisos", on, arrived);
    if !on {
        LIST.with(|l| l.borrow_mut().clear());
        popup::close("toasts");
    }
}

pub fn skin_of(m: &Mod) -> Skin {
    match m.theme() {
        "Papel" => Skin::Solid(Color::hex(0xF6F0E2)),
        "Grafito" => Skin::Solid(Skin::GRAPHITE),
        _ => Skin::of_panel(m),
    }
}

fn arrived(note: Note) {
    let Some(m) = cfg(mods::TOASTS) else { return };
    if FULL.load(Relaxed) {
        return;
    }
    let n = COUNT.replace(COUNT.get() + 1);
    let icon = note.icon.and_then(|p| Image::from_pixels(&crate::gpu(), &p).ok());
    LIST.with(|l| {
        let mut l = l.borrow_mut();
        l.push(Card { n, app: note.app, id: note.id, title: note.title, body: note.body, icon });
        let extra = l.len().saturating_sub(MOST);
        l.drain(..extra);
    });
    if popup::is_open("toasts") {
        popup::redraw("toasts");
    } else if let Some(s) = monitors::all().into_iter().find(|m| m.primary) {
        let place = Place { anchor: rect(s.work.right(), s.work.bottom(), 1.0, 1.0), edge: 3, gap: 14.0 };
        popup::open("toasts", place, skin_of(&m), Box::new(Toasts { theme: m.theme().into(), fixed: None }), false);
    }
    window::timer(LIFE, false, move || expire(n));
}

fn expire(n: u64) {
    let (x, y) = cursor();
    if popup::window_of("toasts").is_some_and(|w| w.rect().contains(x, y)) {
        window::timer(1500, false, move || expire(n));
        return;
    }
    remove(n);
}

fn remove(n: u64) {
    let empty = LIST.with(|l| {
        l.borrow_mut().retain(|c| c.n != n);
        l.borrow().is_empty()
    });
    if empty { popup::close("toasts") } else { popup::redraw("toasts") }
}

pub struct Toasts {
    theme: String,
    fixed: Option<Vec<Card>>,
}

impl Toasts {
    pub fn sample(m: &Mod) -> Toasts {
        let c = |n, app: &str, title: &str, body: &str| Card { n, app: app.into(), id: String::new(), title: title.into(), body: body.into(), icon: None };
        Toasts { theme: m.theme().into(), fixed: Some(vec![c(1, "Correo", "Entradas para el sábado", "Ya están listas, las tienes en el archivo adjunto."), c(2, "Calendario", "Comida con Marta", "Dentro de 15 minutos, en la plaza")]) }
    }
    fn list(&self) -> Vec<Card> {
        self.fixed.clone().unwrap_or_else(|| LIST.with(|l| l.borrow().clone()))
    }
    fn card(&self) -> (f32, f32) {
        match self.theme.as_str() {
            "Compacto" => (340.0, 50.0),
            "Papel" => (350.0, 104.0),
            _ => (360.0, 92.0),
        }
    }
}

impl Panel for Toasts {
    fn size(&mut self, _: &mut Ui) -> (f32, f32) {
        let (w, h) = self.card();
        (w, self.list().len().max(1) as f32 * (h + 10.0) - 10.0)
    }

    fn paint(&mut self, ui: &mut Ui, r: Rect, skin: &Skin) {
        let (w, h) = self.card();
        for (i, t) in self.list().into_iter().enumerate() {
            let c = rect(r.x, r.y + i as f32 * (h + 10.0), w, h);
            let ink = skin.ink(&mut ui.c, c, match self.theme.as_str() {
                "Compacto" => 25.0,
                "Papel" => 3.0,
                "Grafito" => 14.0,
                _ => 22.0,
            });
            let (a, over, _) = ui.pressable(ui::id(("toast", t.n)), c);
            let icon = |ui: &Ui, q: Rect| match &t.icon {
                Some(p) => ui.c.image(p, q, 1.0),
                None => {
                    ui.c.fill(q, q.w * 0.26, ink.accent);
                    ui.c.text(&t.app.chars().take(1).collect::<String>(), q, &Font::ui(q.h * 0.5).weight(650), ink.accent.ink(), Align::Center, VAlign::Middle);
                }
            };
            match self.theme.as_str() {
                "Compacto" => {
                    icon(ui, rect(c.x + 14.0, c.cy() - 12.0, 24.0, 24.0));
                    let f = Font::ui(13.0).weight(650);
                    let tw = ui.c.measure(&t.title, &f, 170.0).0.min(170.0);
                    ui.c.text(&t.title, rect(c.x + 48.0, c.y, tw + 2.0, c.h), &f, ink.text, Align::Left, VAlign::Middle);
                    ui.c.text(&t.body, rect(c.x + 58.0 + tw, c.y, (c.w - tw - 100.0).max(0.0), c.h), &Font::ui(13.0), ink.soft(), Align::Left, VAlign::Middle);
                }
                "Papel" => {
                    ui.c.line(c.x + 18.0, c.y + 34.0, c.right() - 18.0, c.y + 34.0, 1.0, ink.text.fade(0.25));
                    ui.c.text(&t.app, rect(c.x + 18.0, c.y + 10.0, c.w - 60.0, 20.0), &Font::new("Georgia", 12.5, 400).italic(), Color::hex(0x9A4B2C), Align::Left, VAlign::Middle);
                    ui.c.text(&t.title, rect(c.x + 18.0, c.y + 40.0, c.w - 36.0, 24.0), &Font::new("Georgia", 16.0, 700), ink.text, Align::Left, VAlign::Middle);
                    ui.c.text(&t.body, rect(c.x + 18.0, c.y + 65.0, c.w - 36.0, 24.0), &Font::new("Georgia", 13.5, 400), ink.text.fade(0.75), Align::Left, VAlign::Middle);
                }
                _ => {
                    let dark = self.theme == "Grafito";
                    icon(ui, if dark { rect(c.x + 18.0, c.y + 15.0, 18.0, 18.0) } else { rect(c.x + 18.0, c.cy() - 21.0, 42.0, 42.0) });
                    let x = if dark { c.x + 18.0 } else { c.x + 74.0 };
                    ui.c.text(&t.app, rect(if dark { c.x + 46.0 } else { x }, c.y + 13.0, 200.0, 20.0), &Font::ui(12.0).weight(if dark { 650 } else { 400 }), if dark { ink.accent } else { ink.soft() }, Align::Left, VAlign::Middle);
                    ui.c.text(&t.title, rect(x, c.y + 34.0, c.right() - x - 18.0, 20.0), &Font::ui(14.0).weight(650), ink.text, Align::Left, VAlign::Middle);
                    ui.c.text(&t.body, rect(x, c.y + 55.0, c.right() - x - 18.0, 20.0), &Font::ui(13.0), ink.text.fade(0.8), Align::Left, VAlign::Middle);
                }
            }
            let x = rect(c.right() - 36.0, c.y + if h < 60.0 { 12.0 } else { 8.0 }, 26.0, 26.0);
            let mut shut = false;
            if over > 0.01 {
                let b = ui.icon_button(ui::id(("toast-x", t.n)), x, "\u{E711}", 10.0, ink);
                shut = b.clicked;
                if b.hover && !b.clicked {
                    continue;
                }
            }
            if (a.clicked || shut) && self.fixed.is_none() {
                let (n, id) = (t.n, t.id.clone());
                window::timer(0, false, move || {
                    remove(n);
                    if !shut && !id.is_empty() {
                        apps::launch(&crate::island::target(&id));
                    }
                });
            }
        }
    }
}
