//! Whole looks for the desktop: as pictures, and put in place. The app and the menu of the desktop share them.
use crate::bar::{Bar, Status};
use crate::desktop::{Dock, Style, Top};
use crate::island::{State, View_};
use crate::sample::{mine, part, status};
use crate::{apps, world};
use velvet_art::widgets as art;
use velvet_core::island::Island;
use velvet_core::mods::{self, CONTROL, DESKTOP, GLASSOS, Look, Mod, START, TASKBAR};
use velvet_core::widgets::Placed;
use velvet_gfx::{Rect, Ui, rect};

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
    bar.items = mine().into_iter().take(n).collect();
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

/// A full interface: its bar and its dock.
pub fn desktop(ui: &mut Ui, m: &Mod, all: Rect) {
    let style = Style::of(m);
    if m.show_top_bar != Some(false) {
        let mut top = Top::new(style);
        (top.app, top.spaces, top.status) = ("Velvet Desktop".into(), (3, 0), status());
        let h = top.height();
        ui.scope = 1;
        part(ui, rect(0.0, 0.0, all.w, h), |ui| drop(top.paint(ui)));
    }
    let mut dock = Dock::new(m);
    dock.items = mine();
    dock.items.truncate((all.w / 100.0).clamp(3.0, 7.0) as usize);
    let h = dock.height();
    ui.scope = 2;
    part(ui, rect(0.0, all.h - h, all.w, h), |ui| drop(dock.paint(ui)));
    ui.scope = 0;
}

pub fn bar_of(l: &Look) -> Mod {
    let mut m = Mod { id: mods::TASKBAR.into(), is_enabled: true, selected_theme: Some(l.bar.into()), bar_color: l.color.into(), taskbar_edge: l.edge.into(), taskbar_align: l.align.into(), ..Default::default() };
    if l.bar == "Lisa" || l.bar == "Línea" {
        m.bar_opacity = 82;
    }
    m
}

/// The widgets of a set, ready for the desktop.
pub fn widgets_of(l: &velvet_core::mods::Look) -> Vec<Placed> {
    l.widgets
        .iter()
        .enumerate()
        .map(|(i, (id, x, y, scale, accent))| {
            let mut p = Placed { uid: i as u64 + 1, id: id.to_string(), x: *x, y: *y, scale: *scale, ..Default::default() };
            if !accent.is_empty() {
                p.options.insert("accent".into(), accent.to_string());
            }
            p
        })
        .collect()
}

pub fn place(ui: &mut Ui, list: &[Placed], all: Rect, behind: f32) {
    let k = all.w / 1536.0;
    for (i, p) in list.iter().enumerate() {
        let Some(design) = art::find(&p.id) else { continue };
        ui.scope = 10 + i as u64;
        let (w, h) = (design.size.0 * p.scale * k, design.size.1 * p.scale * k);
        widget(ui, design, p, rect(all.w * p.x - w / 2.0, all.h * p.y - h / 2.0, w, h), behind);
    }
    ui.scope = 0;
}

pub fn look(ui: &mut Ui, l: &Look, all: Rect) {
    let d = world::data();
    let mut list = widgets_of(l);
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

/// The mods of a set: its bar, its menus, and no full interface over them.
pub fn dress(all: &mut [Mod], l: &Look) {
    let b = bar_of(l);
    for m in all {
        match m.id.as_str() {
            TASKBAR => {
                (m.is_enabled, m.selected_theme, m.bar_color, m.taskbar_edge, m.taskbar_align, m.bar_opacity) =
                    (true, b.selected_theme.clone(), b.bar_color.clone(), b.taskbar_edge.clone(), b.taskbar_align.clone(), b.bar_opacity);
                m.bar_accent.clear();
            }
            START | CONTROL => {
                m.dress(if m.id == START { l.menus.0 } else { l.menus.1 });
                m.is_enabled = true;
            }
            DESKTOP | GLASSOS => m.is_enabled = false,
            _ => {}
        }
    }
}
