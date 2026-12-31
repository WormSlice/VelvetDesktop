//! Widgets: the collection floating over the wallpaper, as they will look on the desktop.
use crate::kit::{self, DISPLAY, Look, tabs};
use crate::{App, preview};
use serde_json::json;
use velvet_art::widgets as art;
use velvet_core::widgets::Placed;
use velvet_gfx::canvas::Paint;
use velvet_gfx::controls::{Ink, Kind, Scroll};
use velvet_gfx::{Align, Color, Font, Rect, Ui, VAlign, rect, ui};
use velvet_shell::world;

#[derive(Default)]
pub struct Gallery {
    pub group: usize,
    pub scroll: Scroll,
}

pub fn paint(app: &mut App, ui: &mut Ui, r: Rect, look: &Look) {
    // The wallpaper itself is the wall where they hang.
    let view = rect(r.x, 8.0, r.w - 8.0, r.h - 16.0);
    if let Some(i) = app.wall.image() {
        ui.c.cover(i, view, 18.0, 1.0);
    }
    ui.c.layer_round(view, 18.0, 1.0);
    let head = rect(view.x, view.y, view.w, 150.0);
    ui.c.fill(head, 0.0, Paint::Linear((0.0, head.y), (0.0, head.bottom()), vec![(0.0, Color::BLACK.a(0.62)), (0.55, Color::BLACK.a(0.40)), (1.0, Color::BLACK.a(0.0))]));
    let ink = Ink::new(Color::WHITE, look.ink.accent);
    let room = view.w - 230.0;

    let body = rect(view.x, view.y + 108.0, room, view.h - 108.0);
    let id = ui::id("gallery");
    let off = ui.scrolled(id, &app.gallery.scroll);
    let list: Vec<&art::Design> = art::DESIGNS.iter().filter(|d| d.group == art::GROUPS[app.gallery.group]).collect();
    ui.clip(body);
    // Rows as wide as the place, each piece at the size that leaves the row full of air.
    let mut y = body.y + 14.0 - off;
    let mut i = 0;
    let data = world::data();
    const K: f32 = 0.56;
    while i < list.len() {
        let (mut n, mut w) = (0, 0.0);
        while i + n < list.len() && (n == 0 || w + list[i + n].size.0 * K + 40.0 <= body.w - 48.0) && n < 4 {
            w += list[i + n].size.0 * K + 40.0;
            n += 1;
        }
        let row = &list[i..i + n];
        let k = K * ((body.w - 48.0 - 40.0 * n as f32) / (w - 40.0 * n as f32)).clamp(0.5, 1.12);
        let h = row.iter().map(|d| d.size.1 * k).fold(0.0, f32::max);
        let total: f32 = row.iter().map(|d| d.size.0 * k).sum();
        let gap = (body.w - 48.0 - total) / n as f32;
        let mut x = body.x + 24.0 + gap / 2.0;
        for d in row {
            let w = d.size.0 * k;
            let cell = rect(x - gap / 2.0 + 4.0, y, w + gap - 8.0, h + 46.0);
            if cell.bottom() > body.y && cell.y < body.bottom() {
                piece(app, ui, d, cell, rect(x, y + 12.0 + (h - d.size.1 * k) / 2.0, w, d.size.1 * k), view, &data, ink);
            }
            x += w + gap;
        }
        y += h + 58.0;
        i += n;
    }
    ui.unclip();
    let mut s = app.gallery.scroll;
    ui.scroll(id, body, y + off - body.y + 10.0, &mut s, ink);
    app.gallery.scroll = s;

    ui.c.text("Widgets", rect(view.x + 26.0, view.y + 18.0, 300.0, 34.0), &Font::new(DISPLAY, 26.0, 680), Color::WHITE, Align::Left, VAlign::Middle);
    let (pick, _) = tabs(ui, "groups", view.x + 28.0, view.y + 62.0, &art::GROUPS, app.gallery.group, ink);
    if let Some(i) = pick {
        app.gallery.group = i;
        app.gallery.scroll = Scroll::default();
        ui.forget(ui::id((id, "y")));
    }
    ui.c.unlayer();
    placed(app, ui, rect(view.right() - 230.0, view.y, 230.0, view.h), ink);
}

#[allow(clippy::too_many_arguments)]
fn piece(app: &mut App, ui: &mut Ui, d: &'static art::Design, cell: Rect, at: Rect, view: Rect, data: &velvet_art::Data, ink: Ink) {
    let (a, h, _) = ui.pressable(ui::id(("widget", d.id)), cell);
    let behind = app.wall.brightness(view, at);
    let lift = ui.spring(ui::id(("lift", d.id)), h, 0.3, 0.7);
    let t = ui.spring_from(ui::id(("hang", d.id)), 0.0, 1.0, 0.5, 0.85);
    let r = at.inset(-at.w * 0.02 * lift).shift(0.0, (1.0 - t) * 16.0 - 2.0 * lift);
    if t < 0.99 {
        ui.c.layer(None, t.clamp(0.0, 1.0));
    }
    preview::widget(ui, d, &art::sample(d, data), r, behind);
    if t < 0.99 {
        ui.c.unlayer();
    }
    // Its name, and what a click does, when the pointer is on it.
    if h > 0.0 {
        let text = format!("{}   Añadir", d.name);
        let w = ui.c.measure(&text, &Font::ui(12.5).weight(600), 400.0).0 + 48.0;
        let b = rect(cell.cx() - w / 2.0, cell.bottom() - 30.0 + (1.0 - h) * 5.0, w, 28.0);
        ui.c.fill(b, 14.0, Color::hex(0x101014).a(0.78 * h));
        ui.c.icon("\u{E710}", rect(b.x + 10.0, b.y, 16.0, b.h), 11.0, ink.accent.a(h));
        ui.c.text(&text, rect(b.x + 32.0, b.y, w, b.h), &Font::ui(12.5).weight(600), Color::WHITE.a(h), Align::Left, VAlign::Middle);
    }
    if a.clicked {
        add(d);
    }
}

fn add(d: &'static art::Design) {
    kit::ask(json!({ "do": "widget-add", "id": d.id }), move |a| {
        let uid = a.as_ref().and_then(|a| a["uid"].as_u64());
        kit::later(move |app| match uid {
            Some(uid) => {
                app.offer(format!("{} está en tu escritorio", d.name), Some(("Personalizar".into(), Box::new(move |_: &mut App| edit(uid)))));
                app.store.refresh();
            }
            None => app.say("Velvet no está funcionando en el escritorio"),
        });
    });
}

fn edit(uid: u64) {
    kit::tell(json!({ "do": "widget-edit", "uid": uid }));
    // Its panel opens on the desktop: this window makes room.
    if let Some(w) = kit::window() {
        use windows::Win32::UI::WindowsAndMessaging::*;
        velvet_gfx::window::timer(0, false, move || unsafe {
            let _ = ShowWindow(w.hwnd, SW_MINIMIZE);
        });
    }
}

/// The ones on the desktop now.
fn placed(app: &mut App, ui: &mut Ui, r: Rect, ink: Ink) {
    ui.c.layer_round(r, 18.0, 1.0);
    ui.c.fill(rect(r.x, r.y, r.w, r.h), 0.0, Color::hex(0x0E0E11).a(0.66));
    ui.c.unlayer();
    let x = r.x + 18.0;
    ui.c.text("En tu escritorio", rect(x, r.y + 44.0, r.w - 30.0, 26.0), &Font::ui(14.0).weight(620), ink.text, Align::Left, VAlign::Middle);
    let list: Vec<Placed> = app.store.widgets.clone();
    if list.is_empty() {
        ui.c.text("Pulsa uno para ponerlo. Allí lo arrastras, lo agrandas por la esquina y con el botón derecho lo personalizas.", rect(x, r.y + 78.0, r.w - 36.0, 120.0), &Font::ui(12.5).wrap().lead(1.4), ink.soft(), Align::Left, VAlign::Top);
        return;
    }
    let mut y = r.y + 78.0;
    let bottom = r.bottom() - 56.0;
    for p in &list {
        let Some(d) = art::find(&p.id) else { continue };
        if y + 46.0 > bottom {
            break;
        }
        let b = rect(r.x + 8.0, y, r.w - 16.0, 46.0);
        let (a, h, _) = ui.pressable(ui::id(("placed", p.uid)), b);
        ui.c.fill(b, 10.0, ink.text.fade(0.08 * h));
        let pic = rect(b.x + 6.0, b.y + 5.0, 46.0, 36.0);
        let k = (pic.w / d.size.0).min(pic.h / d.size.1);
        ui.scope = p.uid + 100;
        preview::widget(ui, d, p, pic.center(d.size.0 * k, d.size.1 * k), 0.1);
        ui.scope = 0;
        ui.c.text(d.name, rect(b.x + 62.0, b.y, b.w - 96.0, b.h), &Font::ui(13.0), ink.text, Align::Left, VAlign::Middle);
        let x = rect(b.right() - 32.0, b.cy() - 13.0, 26.0, 26.0);
        if ui.icon_button(ui::id(("off", p.uid)), x, "\u{E711}", 10.0, ink).clicked {
            app.store.widgets.retain(|w| w.uid != p.uid);
            kit::tell(json!({ "do": "widget-remove", "uid": p.uid }));
            let (all, name) = (list.clone(), d.name);
            app.offer(
                format!("{name} quitado"),
                Some(("Deshacer".into(), Box::new(move |app: &mut App| app.store.set_widgets(all)))),
            );
        } else if a.clicked {
            edit(p.uid);
        }
        y += 48.0;
    }
    if ui.button(ui::id("clear"), rect(r.x + 14.0, r.bottom() - 46.0, r.w - 28.0, 32.0), "Quitar todos", "\u{E74D}", Kind::Plain, ink) {
        let all = list.clone();
        app.store.set_widgets(vec![]);
        app.offer("El escritorio está despejado", Some(("Deshacer".into(), Box::new(move |app: &mut App| app.store.set_widgets(all)))));
    }
}
