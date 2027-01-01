//! Velvet's taskbar. Eight designs over the same parts: start, search, programs, and the group with the network,
//! sound, battery and clock.
use crate::popup::{self, Entry, Place};
use crate::skin::{self, Skin};
use crate::tasks::{self, Item};
use crate::world::{self, Topic};
use crate::{apps, monitors::Monitor, sys, taskbar};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use velvet_core::mods::{self, Mod};
use velvet_gfx::ui::Id;
use velvet_gfx::window::{self, Kind, View, Window};
use velvet_gfx::{Align, Color, Font, GlassStyle, Image, Rect, Ui, VAlign, rect, ui};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Design {
    /// Edge to edge, one plain colour.
    Plain,
    /// Edge to edge, glass.
    Glass,
    /// Nothing behind the icons.
    Clear,
    /// One floating piece.
    Island,
    /// Start, programs and clock float apart.
    Three,
    /// Each program is its own pill; the active one opens to show its name.
    Pills,
    /// Icons over a line of light that follows the active program.
    Line,
    /// Keys carved in the bar.
    Relief,
}

impl Design {
    pub fn of(theme: &str) -> Design {
        match theme {
            "Cristal" => Design::Glass,
            "Transparente" => Design::Clear,
            "Isla" => Design::Island,
            "Tres islas" => Design::Three,
            "Cápsulas" => Design::Pills,
            "Línea" => Design::Line,
            "Relieve" => Design::Relief,
            _ => Design::Plain,
        }
    }
    pub fn floats(self) -> bool {
        matches!(self, Design::Island | Design::Three | Design::Pills)
    }
}

/// What the end of the bar shows.
#[derive(Clone, Debug, Default)]
pub struct Status {
    pub online: bool,
    pub wifi: Option<u8>,
    pub net_name: String,
    pub volume: f32,
    pub muted: bool,
    pub battery: Option<f32>,
    pub charging: bool,
    pub time: String,
    pub date: String,
}

impl Status {
    pub fn now(seconds: bool) -> Status {
        let n = sys::net::get();
        let c = world::clock();
        let (volume, muted, battery, charging) = world::read(|d| (d.pc.volume, d.pc.muted, d.pc.battery, d.pc.charging));
        Status {
            online: n.online,
            wifi: n.wifi,
            net_name: n.name,
            volume,
            muted,
            battery,
            charging,
            time: if seconds { format!("{}:{:02}:{:02}", c.hour, c.minute, c.second) } else { format!("{}:{:02}", c.hour, c.minute) },
            date: format!("{} {} {}", &c.weekday_name()[..c.weekday_name().char_indices().nth(3).map_or(3, |x| x.0)], c.day, &c.month_name()[..3]),
        }
    }
}

pub fn net_glyph(s: &Status) -> &'static str {
    match s.wifi {
        _ if !s.online => "\u{F384}",
        Some(1) => "\u{E872}",
        Some(2) => "\u{E873}",
        Some(3) => "\u{E874}",
        Some(_) => "\u{E701}",
        None => "\u{E839}",
    }
}

pub fn volume_glyph(v: f32, muted: bool) -> &'static str {
    match v {
        _ if muted => "\u{E74F}",
        v if v < 0.01 => "\u{E992}",
        v if v < 0.34 => "\u{E993}",
        v if v < 0.67 => "\u{E994}",
        _ => "\u{E995}",
    }
}

/// What the person did, for whoever owns the bar.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Start,
    Search,
    Quick,
    Clock,
    Hidden,
    Desktop,
    Open(String),
    NewWindow(String),
    Menu(String),
    BarMenu(f32, f32),
    Hover(String),
    Label(String),
    HoverEnd,
    Volume(f32),
    Reorder(String, usize),
}

struct Drag {
    key: String,
    /// From the start of the icon to the pointer.
    grab: f32,
}

/// The drawing. It knows nothing about windows, so it can be reviewed as a picture.
pub struct Bar {
    pub cfg: Mod,
    pub edge: u32,
    pub items: Vec<Item>,
    pub status: Status,
    pub accent: Color,
    mark_color: Color,
    pub start_open: bool,
    pub quick_open: bool,
    /// Programs asked to open, until their window arrives: they bounce.
    pub waiting: Vec<(String, f64)>,
    drag: Option<Drag>,
    hovered: Option<String>,
    /// Where each thing was drawn, to open its panel next to it.
    pub places: Vec<(String, Rect)>,
}

/// Along the bar and across it, whichever way it goes.
#[derive(Clone, Copy)]
struct Axis {
    vertical: bool,
}

impl Axis {
    fn rect(self, along: f32, across: f32, len: f32, thick: f32) -> Rect {
        if self.vertical { rect(across, along, thick, len) } else { rect(along, across, len, thick) }
    }
    fn along(self, r: &Rect) -> (f32, f32) {
        if self.vertical { (r.y, r.h) } else { (r.x, r.w) }
    }
    fn of(self, p: (f32, f32)) -> f32 {
        if self.vertical { p.1 } else { p.0 }
    }
}

const TIME: Font = Font::new("Segoe UI Variable Text", 12.5, 600);
const DATE: Font = Font::new("Segoe UI Variable Text", 11.0, 400);

impl Bar {
    pub fn new(cfg: Mod, edge: u32) -> Bar {
        Bar {
            accent: Color::parse(&cfg.bar_accent).unwrap_or_else(skin::accent),
            mark_color: Color::WHITE,
            cfg,
            edge,
            items: vec![],
            status: Status::default(),
            start_open: false,
            quick_open: false,
            waiting: vec![],
            drag: None,
            hovered: None,
            places: vec![],
        }
    }

    pub fn design(&self) -> Design {
        Design::of(self.cfg.theme())
    }

    pub fn part(&self, name: &str) -> bool {
        !self.cfg.disabled_parts.iter().any(|p| p == name)
    }

    /// Thickness on screen, in logical pixels. Floating designs leave air around.
    pub fn thickness(&self) -> f32 {
        let t = if self.cfg.bar_size > 0 { self.cfg.bar_size as f32 } else { 48.0 };
        t.clamp(36.0, 96.0) + if self.design().floats() { 12.0 } else { 0.0 }
    }

    fn glass(&self, base: GlassStyle) -> GlassStyle {
        let g = base.solid(self.cfg.glass_blur as f32 / 100.0);
        match Color::parse(&self.cfg.bar_color) {
            Some(c) => g.tint(c.a(0.75)),
            None => g,
        }
    }

    /// One piece of the bar's material. Returns the colour that reads on it.
    fn piece(&self, ui: &mut Ui, r: Rect, radius: f32) -> Color {
        ui.c.glass(r, radius, &self.glass(GlassStyle::REGULAR))
    }

    pub fn paint(&mut self, ui: &mut Ui) -> Vec<Act> {
        let ax = Axis { vertical: self.edge == 0 || self.edge == 2 };
        let d = self.design();
        let full = ui.c.bounds();
        let (len, all) = if ax.vertical { (full.h, full.w) } else { (full.w, full.h) };
        let pad = if d.floats() { 6.0 } else { 0.0 };
        let thick = all - 2.0 * pad;
        let mut acts = vec![];
        self.places.clear();

        // The empty part of the bar.
        let floor = ui.area(ui::id("floor"), full);
        if floor.right && let Some((x, y)) = ui.mouse {
            acts.push(Act::BarMenu(x, y));
        }

        // Sizes.
        let cell = thick * if d == Design::Pills { 1.0 } else { 0.92 };
        let icon = (thick * 0.5).round();
        let gap = match d {
            Design::Pills => 6.0,
            Design::Relief => 4.0,
            _ => 0.0,
        };
        let end = self.tray_length(ui, ax, thick);
        let heads: Vec<&str> = ["start", "search"].into_iter().filter(|p| self.part(p)).collect();
        let head = heads.len() as f32 * (cell + gap);
        let names = self.cfg.show_labels && !ax.vertical;
        let name_font = Font::ui(12.5);
        let wide: Vec<f32> = self
            .items
            .iter()
            .map(|i| {
                let label = names && !i.windows.is_empty() || (d == Design::Pills && i.active && !ax.vertical);
                cell + if label { ui.c.measure(&i.name, &name_font, 140.0).0.min(140.0) + 12.0 } else { 0.0 }
            })
            .collect();
        let edge_air = if d.floats() { 8.0 } else { 6.0 };
        let split = 14.0; // between groups
        let room = (len - 2.0 * edge_air - head - end - 2.0 * split).max(60.0);
        let want: f32 = wide.iter().map(|w| w + gap).sum();
        // More programs than room: everything tightens together.
        let tight = (room / want.max(1.0)).min(1.0);
        let wide: Vec<f32> = wide.iter().map(|w| w * tight).collect();
        let mids = want * tight;

        // Where each group starts.
        let clock_first = self.cfg.tray_at_start == Some(true);
        let align = self.cfg.taskbar_align.as_str();
        let whole = head + mids + split + end;
        let (head_x, mid_x, end_x) = if d == Design::Island {
            let x = match align {
                "start" => edge_air + 6.0,
                "end" => len - edge_air - 6.0 - whole,
                _ => ((len - whole) / 2.0).max(edge_air + 6.0),
            };
            if clock_first { (x + end + split, x + end + split + head, x) } else { (x, x + head, x + head + mids + split) }
        } else {
            let end_x = if clock_first { edge_air } else { len - edge_air - end };
            let (free0, free1) = if clock_first { (edge_air + end + split, len - edge_air) } else { (edge_air, len - edge_air - end - split) };
            let far = if d == Design::Three { split } else { 0.0 };
            let block = head + far + mids;
            let x = match align {
                "start" => free0,
                "end" => free1 - block,
                // Centred on the screen while it fits.
                _ => ((len - block) / 2.0).clamp(free0, (free1 - block).max(free0)),
            };
            if d == Design::Three && align == "center" {
                (free0, ((len - mids) / 2.0).clamp(free0 + head + split, (free1 - mids).max(free0 + head + split)), end_x)
            } else {
                (x, x + head + far, end_x)
            }
        };
        // On a colour the person chose, the accent may not be seen: the marks use the ink.
        let own_accent = self.cfg.bar_color.is_empty() || !self.cfg.bar_accent.is_empty();
        let mids_now = ui.spring(ui::id("mids"), mids, 0.34, 0.9);

        // Material.
        let radius = (self.cfg.bar_radius as f32).min(thick / 2.0);
        let ink = match d {
            Design::Plain | Design::Relief => {
                let c = Color::parse(&self.cfg.bar_color).unwrap_or(Skin::GRAPHITE);
                let o = if d == Design::Relief { 1.0 } else { (self.cfg.bar_opacity as f32 / 100.0).clamp(0.0, 1.0) };
                ui.c.fill(full, 0.0, c.a(o));
                let ink = if o > 0.45 { c.ink() } else { self.over_wallpaper(ui, full) };
                let edge = match self.edge {
                    0 => rect(full.w - 1.0, 0.0, 1.0, full.h),
                    1 => rect(0.0, full.h - 1.0, full.w, 1.0),
                    2 => rect(0.0, 0.0, 1.0, full.h),
                    _ => rect(0.0, 0.0, full.w, 1.0),
                };
                ui.c.fill(edge, 0.0, ink.fade(0.08));
                ink
            }
            Design::Glass => {
                // The glass goes past the screen so only its inner edge bends the light.
                let r = match self.edge {
                    0 => rect(-40.0, -40.0, full.w + 40.0, full.h + 80.0),
                    1 => rect(-40.0, -40.0, full.w + 80.0, full.h + 40.0),
                    2 => rect(0.0, -40.0, full.w + 40.0, full.h + 80.0),
                    _ => rect(-40.0, 0.0, full.w + 80.0, full.h + 40.0),
                };
                self.piece(ui, r, 0.0)
            }
            Design::Clear | Design::Line => self.over_wallpaper(ui, full),
            Design::Island => {
                let x = head_x.min(end_x) - 6.0;
                let r = ax.rect(x, pad, head + mids_now + split + end + 12.0, thick);
                self.piece(ui, r, radius)
            }
            Design::Three => {
                let a = ax.rect(head_x, pad, head, thick);
                let b = ax.rect(mid_x - 4.0, pad, mids_now + 8.0, thick);
                let c = ax.rect(end_x, pad, end, thick);
                let mut shapes = vec![(c, radius)];
                if head > 0.0 {
                    shapes.push((a, radius));
                }
                if mids_now > 1.0 {
                    shapes.push((b, radius));
                }
                ui.c.glass_group(&shapes, &self.glass(GlassStyle::REGULAR))
            }
            Design::Pills => {
                let c = ax.rect(end_x, pad, end, thick);
                self.piece(ui, c, radius)
            }
        };

        self.mark_color = if own_accent { self.accent } else { ink };

        // A line of light under everything.
        if d == Design::Line {
            let r = match self.edge {
                0 => rect(0.0, 10.0, 2.0, full.h - 20.0),
                1 => rect(10.0, 0.0, full.w - 20.0, 2.0),
                2 => rect(full.w - 2.0, 10.0, 2.0, full.h - 20.0),
                _ => rect(10.0, full.h - 2.0, full.w - 20.0, 2.0),
            };
            ui.c.fill(r, 1.0, ink.fade(0.22));
        }

        // Start and search.
        for (n, name) in heads.iter().enumerate() {
            let r = ax.rect(head_x + n as f32 * (cell + gap), pad + (thick - cell) / 2.0, cell, cell);
            self.places.push((name.to_string(), r));
            let (a, h, b) = ui.pressable(ui::id(*name), r);
            let open = *name == "start" && self.start_open;
            self.key(ui, b, h, open, ink, radius);
            if *name == "start" {
                start_mark(ui, b.center(icon * 0.86, icon * 0.86), self.mark_color, ink, h.max(open as u8 as f32));
            } else {
                ui.c.icon("\u{E721}", b, icon * 0.72, ink);
            }
            if a.clicked {
                acts.push(if *name == "start" { Act::Start } else { Act::Search });
            }
            if a.right && *name == "start" {
                acts.push(Act::Menu("start".into()));
            }
            if a.hover {
                self.tell(&mut acts, name, Act::Label(if *name == "start" { "Inicio".into() } else { "Buscar".into() }), true);
            }
        }

        self.programs(ui, ax, d, &wide, gap, mid_x, pad, thick, cell, icon, ink, radius, names, &mut acts);
        self.tray(ui, ax, end_x, pad, thick, ink, radius, &mut acts);

        // Nothing under the pointer any more.
        if self.hovered.is_some() && ui.mouse.is_none_or(|(x, y)| !self.places.iter().any(|p| Some(&p.0) == self.hovered.as_ref() && p.1.contains(x, y))) {
            self.hovered = None;
            acts.push(Act::HoverEnd);
        }
        if !self.waiting.is_empty() {
            ui.animate();
        }
        acts
    }

    fn tell(&mut self, acts: &mut Vec<Act>, key: &str, act: Act, free: bool) {
        if free && self.hovered.as_deref() != Some(key) {
            self.hovered = Some(key.into());
            acts.push(act);
        }
    }

    fn over_wallpaper(&self, ui: &Ui, r: Rect) -> Color {
        let s = ui.c.scale;
        let px = rect(r.x * s + ui.c.origin.0, r.y * s + ui.c.origin.1, r.w * s, r.h * s);
        if ui.c.backdrop.as_ref().is_some_and(|b| b.brightness(px) > 0.62) { Color::hex(0x111114) } else { Color::WHITE }
    }

    /// The background of a button, in the manner of each design.
    #[allow(clippy::too_many_arguments)]
    fn key(&self, ui: &mut Ui, b: Rect, hover: f32, on: bool, ink: Color, radius: f32) {
        let on = on as u8 as f32;
        match self.design() {
            Design::Pills => {
                let g = self.glass(GlassStyle::REGULAR);
                ui.c.glass(b, radius.max(8.0), &GlassStyle { press: hover * 0.5 + on * 0.3, ..g });
            }
            Design::Relief => {
                // A key: light on top, shade below; it sinks when it is on.
                let k = radius.min(b.h / 2.0).min(12.0);
                let b = b.inset(3.0);
                let up = 1.0 - on;
                let dark = ink.luma() > 0.5;
                ui.c.shadow(b, k, 5.0, 2.0, Color::BLACK.a(if dark { 0.45 } else { 0.18 } * up));
                let top = if dark { ink.fade(0.14 * up + 0.05 * hover) } else { Color::WHITE.a(0.95 * up) };
                let low = if dark { ink.fade(0.05 * up + 0.04 * hover) } else { Color::WHITE.a(0.55 * up) };
                ui.c.fill(b, k, velvet_gfx::canvas::Paint::down(b, top, low));
                // Pressed in: darker than the bar, with the shade on top.
                ui.c.fill(b, k, velvet_gfx::canvas::Paint::down(b, Color::BLACK.a(if dark { 0.42 } else { 0.13 } * on), Color::BLACK.a(if dark { 0.22 } else { 0.05 } * on)));
                ui.c.stroke(b, k, 1.0, velvet_gfx::canvas::Paint::down(b, if dark { ink.fade(0.20 * up) } else { Color::WHITE.a(0.9 * up) }, ink.fade(0.05 + 0.06 * on)));
            }
            _ => {
                let k = (radius - 4.0).clamp(6.0, 14.0);
                ui.c.fill(b.inset(b.w.min(b.h) * 0.05), k, ink.fade(0.10 * hover + 0.11 * on));
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn programs(
        &mut self, ui: &mut Ui, ax: Axis, d: Design, wide: &[f32], gap: f32, x0: f32, pad: f32, thick: f32, cell: f32, icon: f32, ink: Color, radius: f32, names: bool,
        acts: &mut Vec<Act>,
    ) {
        let pins = self.items.iter().filter(|i| i.pinned).count();
        // While one is dragged, the rest make room for it.
        let mut order: Vec<usize> = (0..self.items.len()).collect();
        let mouse = ui.mouse.map(|p| ax.of(p));
        let mut drop_at = None;
        if let (Some(g), Some(m)) = (&self.drag, mouse)
            && let Some(from) = self.items.iter().position(|i| i.key == g.key)
        {
            let centre = m - g.grab + wide[from] / 2.0;
            order.retain(|i| *i != from);
            let mut x = x0;
            let mut to = 0;
            for i in &order {
                if centre > x + wide[*i] / 2.0 {
                    to += 1;
                }
                x += wide[*i] + gap;
            }
            // Only pinned programs keep a place of their own.
            let to = to.min(if self.items[from].pinned { pins - 1 } else { pins });
            order.insert(to, from);
            drop_at = Some(to);
        }
        let mut x = x0;
        let mut line: Option<(f32, f32)> = None;
        let mut lifted = None;
        for i in order {
            let it = self.items[i].clone();
            let id = ui::id(("app", &it.key));
            let w = ui.spring_from(ui::id((id, "w")), cell * 0.4, wide[i], 0.34, 0.86);
            let at = ui.spring(ui::id((id, "x")), x, 0.34, 0.9);
            x += wide[i] + gap;
            let mut r = ax.rect(at, pad + (thick - cell) / 2.0, w, cell);
            let dragged = self.drag.as_ref().is_some_and(|g| g.key == it.key);
            if dragged && let (Some(g), Some(m)) = (&self.drag, mouse) {
                let p = m - g.grab;
                if ax.vertical { r.y = p } else { r.x = p }
            }
            self.places.push((it.key.clone(), r));
            let a = self.program(ui, ax, d, id, &it, r, icon, ink, radius, names, dragged, acts);
            if it.active {
                line = Some(ax.along(&r));
            }
            if a.held && self.drag.is_none() && let Some(m) = mouse && (m - ax.of(ui.press)).abs() > 7.0 {
                self.drag = Some(Drag { key: it.key.clone(), grab: ax.of(ui.press) - ax.along(&r).0 });
                self.hovered = None;
                acts.push(Act::HoverEnd);
                ui.animate();
            }
            if dragged {
                lifted = Some((id, a.held));
            }
        }
        match lifted {
            Some((_, false)) => {
                if let (Some(g), Some(to)) = (self.drag.take(), drop_at) {
                    acts.push(Act::Reorder(g.key, to));
                }
                ui.animate();
            }
            None => self.drag = None,
            _ => {}
        }
        if d == Design::Line {
            let shown = ui.on(ui::id("glow"), line.is_some());
            let (lx, lw) = line.unwrap_or((ui.spring_value(ui::id("glow x")).unwrap_or(x0), cell));
            let lx = ui.spring(ui::id("glow x"), lx, 0.36, 0.84);
            let lw = ui.spring(ui::id("glow w"), lw, 0.36, 0.9);
            let r = match self.edge {
                0 => rect(0.0, lx, 3.0, lw),
                1 => rect(lx, 0.0, lw, 3.0),
                2 => rect(ui.c.w - 3.0, lx, 3.0, lw),
                _ => rect(lx, ui.c.h - 3.0, lw, 3.0),
            };
            // Light that rises from the line.
            let (cx, cy) = (r.cx(), r.cy());
            let k = lw.max(cell);
            let clear = self.mark_color.a(0.0);
            ui.c.fill(ui.c.bounds(), 0.0, velvet_gfx::canvas::Paint::Radial((cx, cy), if ax.vertical { (thick * 0.9, k * 0.8) } else { (k * 0.8, thick * 0.9) }, vec![(0.0, self.mark_color.a(0.42 * shown)), (1.0, clear)]));
            ui.c.fill(r, 1.5, self.mark_color.fade(shown));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn program(
        &mut self, ui: &mut Ui, ax: Axis, d: Design, id: Id, it: &Item, r: Rect, icon: f32, ink: Color, radius: f32, names: bool, dragged: bool, acts: &mut Vec<Act>,
    ) -> velvet_gfx::Response {
        let (a, h, b) = ui.pressable(id, r);
        ui.hand = false;
        let born = ui.spring_from(ui::id((id, "born")), 0.4, 1.0, 0.36, 0.72);
        let active = ui.on(ui::id((id, "on")), it.active);
        let lift = ui.on(ui::id((id, "lift")), dragged);
        if d == Design::Pills || d == Design::Relief {
            self.key(ui, b, h, it.active, ink, radius);
        } else if d != Design::Line {
            self.key(ui, b, h.max(lift), false, ink, radius);
            let k = (radius - 4.0).clamp(6.0, 14.0);
            ui.c.fill(b.inset(b.w.min(b.h) * 0.05), k, ink.fade(0.10 * active));
        }
        let label = names && !it.windows.is_empty() || (d == Design::Pills && it.active && !ax.vertical);
        let mut at = if label { rect(b.x, b.y, b.h.min(b.w), b.h) } else { b };
        // Opening: small jumps until its window arrives.
        if let Some(i) = self.waiting.iter().position(|w| w.0 == it.key) {
            let t = ui.time - self.waiting[i].1;
            if !it.windows.is_empty() || t > 5.0 {
                self.waiting.remove(i);
            } else {
                let up = ((t * 1.7).fract() * std::f64::consts::PI).sin() as f32 * 7.0;
                let (dx, dy) = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][self.edge as usize];
                at = at.shift(dx * up, dy * up);
            }
        }
        let grow = born * (1.0 + 0.07 * h + 0.1 * lift);
        if d == Design::Clear || d == Design::Line {
            at = at.shift(0.0, -1.5 * h);
        }
        let ib = at.center(icon * grow, icon * grow);
        let faded = if d == Design::Line { 0.72 + 0.28 * active.max(h) } else { 1.0 };
        match apps::icon(&it.icon).or_else(|| it.windows.first().and_then(|w| apps::window_icon(windows::Win32::Foundation::HWND(w.hwnd as _)))) {
            Some(img) => ui.c.image(&img, ib, born.min(1.0) * faded),
            None => letter(ui, ib, &it.name, ink),
        }
        if label {
            let l = rect(b.x + b.h - 4.0, b.y, b.w - b.h - 6.0, b.h);
            ui.clip(l);
            ui.c.text(&it.name, rect(l.x, l.y, l.w, l.h), &Font::ui(12.5), ink.fade(0.9), Align::Left, VAlign::Middle);
            ui.unclip();
        }
        if d != Design::Line {
            self.mark(ui, id, it, b, ink, active);
        }

        if a.clicked && self.drag.is_none() {
            if it.windows.is_empty() {
                self.waiting.retain(|w| w.0 != it.key);
                self.waiting.push((it.key.clone(), ui.time));
            }
            acts.push(Act::Open(it.key.clone()));
        }
        if a.middle {
            acts.push(Act::NewWindow(it.key.clone()));
        }
        if a.right {
            acts.push(Act::Menu(it.key.clone()));
        }
        if a.hover && !a.held && self.drag.is_none() {
            self.tell(acts, &it.key, Act::Hover(it.key.clone()), true);
        }
        a
    }

    /// Under the icon: whether it is open, how many windows, and which one is in front.
    fn mark(&self, ui: &mut Ui, id: Id, it: &Item, b: Rect, ink: Color, active: f32) {
        let open = ui.on(ui::id((id, "open")), !it.windows.is_empty());
        if open <= 0.01 {
            return;
        }
        let two = ui.on(ui::id((id, "two")), it.windows.len() > 1);
        let len = 5.0 + 11.0 * active;
        let color = ink.fade(0.5).mix(self.mark_color, active);
        let inset = if self.design() == Design::Relief { 6.5 } else { 3.0 };
        let dot = |shift: f32, len: f32, k: f32| {
            let len = len * open;
            let r = match self.edge {
                0 => rect(b.x + inset - 1.0, b.cy() + shift - len / 2.0, 3.0, len),
                1 => rect(b.cx() + shift - len / 2.0, b.y + inset - 1.0, len, 3.0),
                2 => rect(b.right() - inset - 2.0, b.cy() + shift - len / 2.0, 3.0, len),
                _ => rect(b.cx() + shift - len / 2.0, b.bottom() - inset - 2.0, len, 3.0),
            };
            ui.c.fill(r, 1.5, color.fade(k * open));
        };
        dot(-3.5 * two, len, 1.0);
        if two > 0.01 {
            dot(len / 2.0 + 3.5, 5.0, two * 0.8);
        }
    }

    /// Icons that go together in the quick settings button.
    fn quick(&self) -> Vec<(&'static str, String)> {
        let s = &self.status;
        let mut v = vec![];
        if self.part("network") {
            v.push((net_glyph(s), if s.online { s.net_name.clone() } else { "Sin conexión".into() }));
        }
        if self.part("volume") {
            v.push((volume_glyph(s.volume, s.muted), if s.muted { "Sin sonido".into() } else { format!("Volumen {:.0} %", s.volume * 100.0) }));
        }
        if self.part("battery") && let Some(b) = s.battery {
            v.push(("bat", format!("Batería {:.0} %{}", b * 100.0, if s.charging { ", cargando" } else { "" })));
        }
        v
    }

    fn clock_width(&self, ui: &Ui) -> f32 {
        let s = &self.status;
        // Digits have the same width, so the bar does not shake every minute; zeros stand for any time.
        let any: String = s.time.chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect();
        let t = ui.c.measure(&any, &TIME, 1e4).0;
        t.max(if self.part("date") { ui.c.measure(&s.date, &DATE, 1e4).0 } else { 0.0 }) + 20.0
    }

    fn tray_length(&self, ui: &Ui, ax: Axis, thick: f32) -> f32 {
        let n = self.quick().len() as f32;
        let one = if ax.vertical { 26.0 } else { 27.0 };
        let mut w = 6.0;
        if self.part("hidden") {
            w += 26.0;
        }
        if n > 0.0 {
            w += n * one + 14.0;
        }
        if self.part("clock") {
            w += if ax.vertical { if self.part("date") { 58.0 } else { 40.0 } } else { self.clock_width(ui) };
        }
        if self.part("desktop") {
            w += 9.0;
        }
        let _ = thick;
        w
    }

    #[allow(clippy::too_many_arguments)]
    fn tray(&mut self, ui: &mut Ui, ax: Axis, x0: f32, pad: f32, thick: f32, ink: Color, radius: f32, acts: &mut Vec<Act>) {
        let k = (radius - 4.0).clamp(6.0, 14.0);
        let mut x = x0 + 3.0;
        let air = thick * 0.1;
        let mut next = |len: f32| {
            let r = ax.rect(x, pad + air, len, thick - 2.0 * air);
            x += len;
            r
        };
        if self.part("hidden") {
            let r = next(26.0);
            self.places.push(("hidden".into(), r));
            let (a, h, b) = ui.pressable(ui::id("hidden"), r);
            ui.c.fill(b, k, ink.fade(0.10 * h));
            ui.c.icon(["\u{E974}", "\u{E972}", "\u{E973}", "\u{E971}"][self.edge as usize], b, 11.0, ink.fade(0.8));
            if a.clicked {
                acts.push(Act::Hidden);
            }
            if a.hover {
                self.tell(acts, "hidden", Act::Label("Iconos ocultos".into()), true);
            }
        }
        let q = self.quick();
        if !q.is_empty() {
            let one = if ax.vertical { 26.0 } else { 27.0 };
            let r = next(q.len() as f32 * one + 14.0);
            self.places.push(("quick".into(), r));
            let (a, h, b) = ui.pressable(ui::id("quick"), r);
            ui.c.fill(b, k, ink.fade(0.10 * h.max(self.quick_open as u8 as f32)));
            let (from, across) = if ax.vertical { (b.y, b.x) } else { (b.x, b.y) };
            for (i, (g, _)) in q.iter().enumerate() {
                let c = ax.rect(from + 7.0 + i as f32 * one, across, one, if ax.vertical { b.w } else { b.h });
                if *g == "bat" {
                    battery(ui, c.center(21.0, 11.0), self.status.battery.unwrap_or(0.0), self.status.charging, ink);
                } else {
                    ui.c.icon(g, c, 15.5, ink);
                }
            }
            if a.clicked {
                acts.push(Act::Quick);
            }
            if a.hover {
                if ui.wheel != 0.0 {
                    acts.push(Act::Volume(ui.wheel * 0.02));
                }
                let text = q.iter().map(|x| x.1.as_str()).collect::<Vec<_>>().join("\n");
                self.tell(acts, "quick", Act::Label(text), true);
            }
        }
        if self.part("clock") {
            let date = self.part("date");
            let r = next(if ax.vertical { if date { 58.0 } else { 40.0 } } else { self.clock_width(ui) });
            self.places.push(("clock".into(), r));
            let (a, h, b) = ui.pressable(ui::id("clock"), r);
            ui.c.fill(b, k, ink.fade(0.10 * h));
            let s = &self.status;
            if ax.vertical {
                let mut p = s.time.splitn(2, ':');
                let (hh, mm) = (p.next().unwrap_or(""), p.next().unwrap_or(""));
                let big = TIME.size(14.0);
                let top = if date { b.y + 4.0 } else { b.cy() - 17.0 };
                ui.c.label(hh, b.cx(), top, &big, ink, Align::Center);
                ui.c.label(&mm[..mm.len().min(2)], b.cx(), top + 16.0, &big, ink, Align::Center);
                if date {
                    let day = s.date.split(' ').nth(1).unwrap_or("");
                    let mon = s.date.split(' ').nth(2).unwrap_or("");
                    ui.c.label(&format!("{day} {mon}"), b.cx(), top + 35.0, &DATE.size(10.0), ink.fade(0.75), Align::Center);
                }
            } else if date {
                // Two lines, optically centred.
                ui.c.text(&s.time, rect(b.x, b.cy() - 17.0, b.w - 10.0, 18.0), &TIME, ink, Align::Right, VAlign::Middle);
                ui.c.text(&s.date, rect(b.x, b.cy() - 0.5, b.w - 10.0, 16.0), &DATE, ink.fade(0.78), Align::Right, VAlign::Middle);
            } else {
                ui.c.text(&s.time, b, &TIME.size(13.5), ink, Align::Center, VAlign::Middle);
            }
            if a.clicked {
                acts.push(Act::Clock);
            }
            if a.hover {
                let c = world::clock();
                let text = format!("{}, {} de {} de {}", c.weekday_name(), c.day, c.month_name(), c.year);
                self.tell(acts, "clock", Act::Label(text), true);
            }
        }
        if self.part("desktop") {
            let mut r = next(9.0);
            // Up to the very corner of the screen: the easiest place to reach.
            if !self.design().floats() && self.cfg.tray_at_start != Some(true) {
                r = if ax.vertical { rect(0.0, r.y, ui.c.w, ui.c.h - r.y) } else { rect(r.x, 0.0, ui.c.w - r.x, ui.c.h) };
            }
            let (a, h, _) = ui.pressable(ui::id("desktop"), r);
            ui.hand = false;
            let l = if ax.vertical { r.center(16.0, 1.5) } else { r.center(1.5, 16.0) };
            ui.c.fill(l, 0.75, ink.fade(0.18 + 0.6 * h));
            if a.clicked {
                acts.push(Act::Desktop);
            }
        }
    }
}

/// Four tiles that open a little when hovered.
pub fn start_mark(ui: &mut Ui, r: Rect, accent: Color, ink: Color, on: f32) {
    let s = r.w;
    let gap = s * (0.09 + 0.05 * on);
    let t = (s - gap) / 2.0;
    let color = accent.mix(ink, 0.12);
    for (i, (dx, dy)) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].into_iter().enumerate() {
        let b = rect(r.x + dx * (t + gap), r.y + dy * (t + gap), t, t);
        ui.c.fill(b, t * 0.28, color.fade([1.0, 0.78, 0.78, 0.6][i]));
    }
}

/// First letter on a soft tile, while the icon arrives or if there is none.
pub fn letter(ui: &Ui, r: Rect, name: &str, ink: Color) {
    ui.c.fill(r, r.w * 0.24, ink.fade(0.14));
    let l: String = name.chars().find(|c| c.is_alphanumeric()).map(|c| c.to_uppercase().collect()).unwrap_or("?".into());
    ui.c.text(&l, r, &Font::ui(r.w * 0.5).weight(600), ink.fade(0.9), Align::Center, VAlign::Middle);
}

pub fn battery(ui: &Ui, r: Rect, level: f32, charging: bool, ink: Color) {
    let body = rect(r.x, r.y, r.w - 2.5, r.h);
    ui.c.stroke(body, 3.2, 1.1, ink.fade(0.55));
    ui.c.fill(rect(body.right() + 0.8, r.cy() - 2.0, 1.6, 4.0), 0.8, ink.fade(0.55));
    let color = if charging {
        Color::hex(0x34C759)
    } else if level < 0.2 {
        Color::hex(0xFF453A)
    } else {
        ink
    };
    let i = body.inset(2.0);
    ui.c.fill(Rect { w: (i.w * level.clamp(0.0, 1.0)).max(2.0), ..i }, 1.6, color);
    if charging {
        ui.c.icon("\u{E945}", body, 8.5, ink);
    }
}

// ---------- The windows that show it ----------

struct BarView {
    bar: Bar,
    mon: Monitor,
}

struct Live {
    win: Rc<Window>,
    mon: Monitor,
    edge: u32,
    /// Fully seen, when it hides by itself.
    home: Rect,
    away: Cell<bool>,
}

thread_local! {
    static BARS: RefCell<Vec<Live>> = Default::default();
    static CFG: RefCell<Option<Mod>> = const { RefCell::new(None) };
    static PLACES: RefCell<Vec<(String, Place)>> = Default::default();
    static HOVER: RefCell<Option<u64>> = const { RefCell::new(None) };
    /// Set by the start menu and the control centre when they are on.
    pub static ON_START: RefCell<Option<Rc<dyn Fn()>>> = const { RefCell::new(None) };
    pub static ON_QUICK: RefCell<Option<Rc<dyn Fn(Place)>>> = const { RefCell::new(None) };
}

impl View for BarView {
    fn paint(&mut self, ui: &mut Ui, win: &Window) {
        skin::behind(ui, win);
        self.bar.items = tasks::items();
        self.bar.status = Status::now(self.bar.cfg.show_seconds);
        self.bar.start_open = popup::is_open("start");
        self.bar.quick_open = popup::is_open("control");
        let acts = self.bar.paint(ui);
        // Next minute (or second).
        let c = world::clock();
        ui.after(if self.bar.cfg.show_seconds { 1.0 - c.ms as f32 / 1000.0 } else { 60.0 - c.second as f32 - c.ms as f32 / 1000.0 } + 0.02);
        let (o, s) = (win.rect(), win.scale());
        if self.mon.primary {
            let edge = self.bar.edge;
            let v = self.bar.places.iter().filter(|p| p.0 == "start" || p.0 == "quick").map(|(n, r)| (n.clone(), Place { anchor: rect(o.x + r.x * s, o.y + r.y * s, r.w * s, r.h * s), edge, gap: 12.0 })).collect();
            PLACES.with(|p| *p.borrow_mut() = v);
        }
        if acts.is_empty() {
            return;
        }
        for a in acts {
            let key = match &a {
                Act::Open(k) | Act::NewWindow(k) | Act::Menu(k) | Act::Hover(k) => k.clone(),
                Act::Label(_) => self.bar.hovered.clone().unwrap_or_default(),
                Act::Start => "start".into(),
                Act::Quick => "quick".into(),
                _ => String::new(),
            };
            let r = match &a {
                Act::BarMenu(x, y) => rect(*x, *y, 1.0, 1.0),
                _ => self.bar.places.iter().find(|p| p.0 == key).map(|p| p.1).unwrap_or_default(),
            };
            let anchor = rect(o.x + r.x * s, o.y + r.y * s, r.w * s, r.h * s);
            let place = Place { anchor, edge: self.bar.edge, gap: 10.0 };
            let item = self.bar.items.iter().find(|i| i.key == key).cloned();
            let cfg = self.bar.cfg.clone();
            // Outside of the painting: these open other windows.
            window::timer(0, false, move || act(&a, item.clone(), place, Skin::of_bar(&cfg)));
        }
    }

    fn message(&mut self, win: &Window, msg: u32, w: WPARAM, _: LPARAM) -> Option<isize> {
        if msg == taskbar::CALLBACK {
            // Another bar or the screen changed: ask for the place again.
            if w.0 as u32 == windows::Win32::UI::Shell::ABN_POSCHANGED && self.reserves() {
                win.set_rect(taskbar::reserve(win.hwnd, self.mon.rect, self.bar.edge, (self.bar.thickness() * self.mon.scale).round()));
            }
            return Some(0);
        }
        None
    }

    fn close(&mut self, _: &Window) -> bool {
        false
    }
}

impl BarView {
    fn reserves(&self) -> bool {
        !self.bar.cfg.autohide
    }
}

/// The edge the person chose, or the one Windows' bar was on.
fn edge_of(m: &Mod) -> u32 {
    match m.taskbar_edge.as_str() {
        "left" => 0,
        "top" => 1,
        "right" => 2,
        "bottom" => 3,
        _ => taskbar::place().map_or(3, |p| p.0),
    }
}

/// Shows, changes or takes away the bar, as the mods say.
pub fn apply() {
    let all = mods::load();
    let full = crate::desktop::chosen(&all).is_some();
    // A full desktop brings its own bars.
    let m = all.into_iter().find(|m| m.id == mods::TASKBAR).filter(|m| m.is_enabled && !full);
    if CFG.with(|c| *c.borrow() == m) && BARS.with(|b| b.borrow().is_empty()) == m.is_none() {
        return;
    }
    let was = CFG.with(|c| c.replace(m.clone()));
    watch_pointer(m.as_ref().is_some_and(|m| m.autohide));
    close_bars();
    let Some(m) = m else {
        if was.is_some() && !full {
            taskbar::show();
        }
        return;
    };
    let edge = edge_of(&m);
    taskbar::hide();
    for mon in crate::monitors::all().into_iter().filter(|x| x.primary || m.all_monitors) {
        let bar = Bar::new(m.clone(), edge);
        let size = (bar.thickness() * mon.scale).round();
        let s = mon.rect;
        let r = match edge {
            0 => rect(s.x, s.y, size, s.h),
            1 => rect(s.x, s.y, s.w, size),
            2 => rect(s.right() - size, s.y, size, s.h),
            _ => rect(s.x, s.bottom() - size, s.w, size),
        };
        let kind = Kind::Overlay { topmost: true, activate: false, click_through: false };
        match Window::new(&crate::gpu(), "Barra de Velvet", kind, r, Box::new(BarView { bar, mon: mon.clone() })) {
            Ok(win) => {
                let home = if m.autohide { r } else { taskbar::reserve(win.hwnd, mon.rect, edge, size) };
                win.set_rect(home);
                win.accept_files();
                if crate::desk::DETACHED.load(std::sync::atomic::Ordering::Relaxed) {
                    win.render();
                } else {
                    win.show(false);
                }
                BARS.with(|b| b.borrow_mut().push(Live { win, mon, edge, home, away: Cell::new(false) }));
            }
            Err(e) => crate::log(&format!("barra: {e}")),
        }
    }
}

pub fn set_places(v: Vec<(String, Place)>) {
    PLACES.with(|p| *p.borrow_mut() = v);
}

/// How much of the top of the main screen the bar keeps for itself, in pixels.
pub fn top() -> f32 {
    let auto = CFG.with(|c| c.borrow().as_ref().is_some_and(|m| m.autohide));
    BARS.with(|b| b.borrow().iter().find(|b| b.edge == 1 && b.mon.primary && !auto).map_or(0.0, |b| b.home.bottom() - b.mon.rect.y))
}

pub fn is_on() -> bool {
    CFG.with(|c| c.borrow().is_some())
}

/// Where one of the parts of the bar is on the main screen, to open its panel next to it.
pub fn place_of(part: &str) -> Place {
    if let Some(p) = PLACES.with(|p| p.borrow().iter().find(|x| x.0 == part).map(|x| x.1)) {
        return p;
    }
    // Windows' own bar.
    let b = taskbar::buttons();
    let edge = taskbar::place().map_or(3, |p| p.0);
    let m = crate::monitors::all().into_iter().find(|m| m.primary).map(|m| m.rect).unwrap_or(rect(0.0, 0.0, 1920.0, 1080.0));
    let r = match part {
        "start" => b.map(|b| b.0),
        _ => b.map(|b| b.1),
    };
    let anchor = r.filter(|r| r.w > 0.0).unwrap_or(match (edge, part) {
        (1, "start") => rect(m.cx(), m.y, 1.0, 48.0),
        (1, _) => rect(m.right() - 150.0, m.y, 1.0, 48.0),
        (_, "start") => rect(m.cx(), m.bottom() - 48.0, 1.0, 48.0),
        _ => rect(m.right() - 150.0, m.bottom() - 48.0, 1.0, 48.0),
    });
    Place { anchor, edge, gap: 12.0 }
}

fn close_bars() {
    PLACES.with(|p| p.borrow_mut().clear());
    for b in BARS.with(|b| b.take()) {
        taskbar::release(b.win.hwnd);
        b.win.destroy();
    }
}

/// Windows' bar goes back to its place.
pub fn stop() {
    close_bars();
    CFG.with(|c| *c.borrow_mut() = None);
    taskbar::leave();
}

pub fn start() {
    // A crash may have left Windows' bar hidden.
    taskbar::give_back();
    apps::start();
    tasks::start();
    apply();
    for t in [Topic::Windows, Topic::Volume, Topic::Status] {
        world::on(t, redraw);
    }
    world::on(Topic::Config, apply);
    world::on(Topic::Windows, full_screen);
    world::need(Topic::Volume, "barra", true);
    world::need(Topic::Status, "barra", true);
    if let Some(w) = crate::walls::get() {
        w.on_backdrop(|| {
            redraw();
            popup::redraw_all();
        });
    }
}

pub fn redraw() {
    BARS.with(|b| b.borrow().iter().for_each(|b| b.win.redraw()));
}

/// Nothing over a film or a game.
fn full_screen() {
    let full = tasks::fullscreen();
    BARS.with(|b| {
        for b in b.borrow().iter() {
            let hide = full == Some(b.mon.handle);
            if hide && b.win.is_shown() {
                b.win.hide();
            } else if !hide && !b.win.is_shown() {
                b.win.show(false);
            }
        }
    });
}

/// The timer of `auto_hide`, only while the mod asks for it.
fn watch_pointer(on: bool) {
    thread_local!(static TIMER: Cell<Option<u64>> = const { Cell::new(None) });
    TIMER.with(|t| match (on, t.get()) {
        (true, None) => t.set(Some(window::timer(120, true, auto_hide))),
        (false, Some(id)) => {
            window::stop_timer(id);
            t.set(None);
        }
        _ => {}
    });
}

/// Slides away while nobody needs it, and comes back when the pointer touches the edge.
fn auto_hide() {
    let mut p = windows::Win32::Foundation::POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    let (x, y) = (p.x as f32, p.y as f32);
    BARS.with(|b| {
        for b in b.borrow().iter() {
            let near = if b.away.get() {
                let s = b.mon.rect;
                let edge = match b.edge {
                    0 => rect(s.x, s.y, 2.0, s.h),
                    1 => rect(s.x, s.y, s.w, 2.0),
                    2 => rect(s.right() - 2.0, s.y, 2.0, s.h),
                    _ => rect(s.x, s.bottom() - 2.0, s.w, 2.0),
                };
                edge.contains(x, y)
            } else {
                b.home.inset(-8.0).contains(x, y) || popup::any_open()
            };
            if near == b.away.get() {
                b.away.set(!near);
                let t = b.home.w.min(b.home.h);
                let out = [(-t, 0.0), (0.0, -t), (t, 0.0), (0.0, t)][b.edge as usize];
                b.win.slide(if near { (0.0, 0.0) } else { out }, 0.26);
                b.win.let_through(!near);
            }
        }
    });
}

pub fn act(a: &Act, item: Option<Item>, place: Place, skin: Skin) {
    if !matches!(a, Act::Hover(_) | Act::Label(_) | Act::HoverEnd | Act::Volume(_)) {
        end_hover();
    }
    match a {
        Act::Start => match ON_START.with(|f| f.borrow().clone()) {
            Some(f) => f(),
            // Windows' own.
            None => tasks::press(&[VK_LWIN]),
        },
        Act::Search => tasks::press(&[VK_LWIN, VK_S]),
        Act::Quick => match ON_QUICK.with(|f| f.borrow().clone()) {
            Some(f) => f(place),
            None => tasks::press(&[VK_LWIN, VK_A]),
        },
        Act::Clock => tasks::press(&[VK_LWIN, VK_N]),
        Act::Desktop => tasks::press(&[VK_LWIN, VK_D]),
        Act::Hidden => taskbar::open_hidden_icons(),
        Act::Volume(d) => sys::audio::set_volume((world::read(|x| x.pc.volume) + d).clamp(0.0, 1.0)),
        Act::Open(_) => {
            let Some(it) = item else { return };
            match it.windows.len() {
                0 => apps::launch(&it.launch),
                1 => tasks::activate_or_minimize(it.windows[0].hwnd),
                _ => show_windows(&it, place, skin, true),
            }
        }
        Act::NewWindow(_) => {
            if let Some(it) = item {
                apps::launch(&it.launch);
            }
        }
        Act::Menu(k) if k == "start" => tasks::press(&[VK_LWIN, VK_X]),
        Act::Menu(_) => {
            if let Some(it) = item {
                popup::menu(place, skin, program_menu(it));
            }
        }
        Act::BarMenu(..) => popup::menu(
            place,
            skin,
            vec![
                Entry::item("\u{E9D9}", "Administrador de tareas", || crate::open("taskmgr.exe")),
                Entry::item("\u{E7F4}", "Mostrar el escritorio", || tasks::press(&[VK_LWIN, VK_D])),
                Entry::Line,
                Entry::item("\u{E713}", "Configurar la barra", || crate::open_app(&format!("mods/{}", velvet_core::mods::TASKBAR))),
            ],
        ),
        Act::Hover(_) => {
            let Some(it) = item else { return };
            hover_soon(move || {
                if it.windows.is_empty() {
                    popup::open("label", place, skin, Box::new(popup::Label(it.name.clone())), false);
                } else {
                    show_windows(&it, place, skin, false);
                }
            });
        }
        Act::Label(t) => {
            let t = t.clone();
            hover_soon(move || popup::open("label", place, skin, Box::new(popup::Label(t.clone())), false));
        }
        Act::HoverEnd => {
            stop_hover();
            popup::close("label");
            // The previews stay while the pointer goes to them.
            window::timer(220, false, || {
                if !crate::preview::has_mouse() {
                    popup::close("windows");
                }
            });
        }
        Act::Reorder(key, to) => {
            let mut v = tasks::pins();
            let from = v.iter().position(|p| format!("pin:{}", p.key) == *key);
            if let Some(f) = from {
                let p = v.remove(f);
                v.insert((*to).min(v.len()), p);
                tasks::set_pins(v);
            } else if let Some(it) = item.or_else(|| tasks::items().into_iter().find(|i| i.key == *key)) {
                // Dropped among the pinned ones: pinned there.
                if *to < v.len() {
                    tasks::toggle_pin(&it);
                    let mut v = tasks::pins();
                    if let Some(p) = v.pop() {
                        v.insert(*to, p);
                    }
                    tasks::set_pins(v);
                }
            }
        }
    }
}

fn show_windows(it: &Item, place: Place, skin: Skin, clicked: bool) {
    popup::close("label");
    popup::open("windows", place, skin, Box::new(crate::preview::Previews::new(it.clone())), false);
    let _ = clicked;
}

fn program_menu(it: Item) -> Vec<Entry> {
    let mut v = vec![Entry::Title(it.name.clone(), apps::icon(&it.icon)), Entry::Line];
    let launch = it.launch.clone();
    v.push(Entry::item("\u{E8A7}", if it.windows.is_empty() { "Abrir" } else { "Abrir otra ventana" }, move || apps::launch(&launch)));
    let i = it.clone();
    v.push(Entry::item(if it.pinned { "\u{E77A}" } else { "\u{E718}" }, if it.pinned { "Quitar de la barra" } else { "Fijar en la barra" }, move || tasks::toggle_pin(&i)));
    if !it.windows.is_empty() {
        v.push(Entry::Line);
        let w = it.windows.clone();
        v.push(Entry::item("\u{E921}", "Minimizar", move || w.iter().for_each(|w| tasks::minimize(w.hwnd))));
        let w = it.windows.clone();
        v.push(Entry::item("\u{E8BB}", if it.windows.len() > 1 { "Cerrar todas las ventanas" } else { "Cerrar la ventana" }, move || w.iter().for_each(|w| tasks::close(w.hwnd))));
    }
    v
}

fn stop_hover() {
    if let Some(t) = HOVER.with(|h| h.take()) {
        window::stop_timer(t);
    }
}

fn end_hover() {
    stop_hover();
    popup::close("label");
    popup::close("windows");
}

/// Labels wait a moment; once one is up, the next ones come at once.
fn hover_soon(f: impl Fn() + 'static) {
    stop_hover();
    let quick = popup::is_open("label") || popup::is_open("windows");
    popup::close("label");
    popup::close("windows");
    let t = window::timer(if quick { 30 } else { 420 }, false, f);
    HOVER.with(|h| *h.borrow_mut() = Some(t));
}

/// Icon of an item for the panels of the bar.
pub fn icon_of(it: &Item) -> Option<Image> {
    apps::icon(&it.icon)
}
