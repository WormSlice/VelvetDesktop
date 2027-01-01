//! A still picture of the screen on top of it: to cut a piece and draw on it, or to pick a colour.
use super::*;
use std::rc::Rc;
use velvet_gfx::image::{self, Pixels, save_pixels};
use velvet_gfx::window::{Kind, View, Window};
use velvet_gfx::{Align, Canvas, Color, Font, Image, VAlign, ui};
use windows::Win32::UI::Shell::{FOLDERID_Pictures, FOLDERID_Screenshots};

#[derive(Clone, Copy, PartialEq, Hash)]
enum Tool {
    Pen,
    Arrow,
    Box,
    Hide,
}

const TOOLS: [(Tool, &str); 4] = [(Tool::Pen, "\u{E70F}"), (Tool::Arrow, "\u{EA47}"), (Tool::Box, "\u{E739}"), (Tool::Hide, "\u{E747}")];
const COLORS: [u32; 5] = [0xE5383B, 0xF4B942, 0x2FA66B, 0x2F80ED, 0xFFFFFF];

#[derive(Clone)]
struct Mark {
    tool: Tool,
    color: Color,
    pts: Vec<(f32, f32)>,
}

impl Mark {
    fn draw(&self, c: &Canvas) {
        let (Some(a), Some(b)) = (self.pts.first().copied(), self.pts.last().copied()) else { return };
        let r = between(a, b);
        match self.tool {
            Tool::Pen => c.curve(&self.pts, 3.5, self.color),
            Tool::Box => c.stroke(r, 4.0, 3.0, self.color),
            Tool::Hide => c.fill(r, 3.0, Color::hex(0x101114)),
            Tool::Arrow => {
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let n = dx.hypot(dy).max(0.01);
                let (ux, uy, k) = (dx / n, dy / n, (n * 0.4).min(17.0));
                c.line(a.0, a.1, b.0, b.1, 3.5, self.color);
                for s in [-1.0, 1.0] {
                    c.line(b.0, b.1, b.0 - ux * k + uy * k * 0.62 * s, b.1 - uy * k - ux * k * 0.62 * s, 3.5, self.color);
                }
            }
        }
    }
}

fn between(a: (f32, f32), b: (f32, f32)) -> Rect {
    rect(a.0.min(b.0), a.1.min(b.1), (a.0 - b.0).abs(), (a.1 - b.1).abs())
}

/// To whole pixels of the screen, so the piece comes out as it was.
fn snap(r: Rect, s: f32) -> Rect {
    let (x, y) = ((r.x * s).round(), (r.y * s).round());
    rect(x / s, y / s, (((r.right() * s).round() - x) / s).max(1.0 / s), (((r.bottom() * s).round() - y) / s).max(1.0 / s))
}

struct Shot {
    img: Image,
    px: Pixels,
    picking: bool,
    /// The windows there were, from front to back, in this picture.
    windows: Vec<Rect>,
    sel: Option<Rect>,
    from: Option<(f32, f32)>,
    marks: Vec<Mark>,
    now: Option<Mark>,
    tool: Option<Tool>,
    color: usize,
    scale: f32,
}

thread_local! {
    static LIVE: RefCell<Option<Rc<Window>>> = const { RefCell::new(None) };
    static BUSY: Cell<bool> = const { Cell::new(false) };
}

fn close() {
    if let Some(w) = LIVE.with(|l| l.borrow_mut().take()) {
        w.destroy();
    }
}

pub fn open(picking: bool) {
    if BUSY.get() || LIVE.with(|l| l.borrow().is_some()) {
        return;
    }
    popup::close_all();
    ["keys", "osd", "note"].iter().for_each(|n| popup::close(n));
    let (x, y) = cursor();
    let Some(m) = crate::skin::monitor_at(x, y) else { return };
    BUSY.set(true);
    crate::sys::spawn(move || {
        // Our panels take a moment to leave.
        std::thread::sleep(std::time::Duration::from_millis(160));
        let windows: Vec<Rect> = wins::visible().into_iter().map(|h| wins::frame(h).and(m.rect)).filter(|r| r.w > 40.0 && r.h > 40.0).map(|r| rect((r.x - m.rect.x) / m.scale, (r.y - m.rect.y) / m.scale, r.w / m.scale, r.h / m.scale)).collect();
        let px = crate::fx::screen(m.rect);
        post(move || {
            BUSY.set(false);
            let Some(px) = px else { return crate::log("captura: Windows no deja copiar la pantalla") };
            let gpu = crate::gpu();
            let go = || -> velvet_gfx::Result<()> {
                let img = Image::from_pixels(&gpu, &px)?;
                let view = Shot { img, px, picking, windows, sel: None, from: None, marks: vec![], now: None, tool: None, color: 0, scale: m.scale };
                let kind = Kind::Overlay { topmost: true, activate: true, click_through: false };
                let win = Window::new(&gpu, "Captura de Velvet", kind, m.rect, Box::new(view))?;
                crate::tasks::let_others_come_forward();
                win.show(true);
                LIVE.with(|l| *l.borrow_mut() = Some(win));
                Ok(())
            };
            if let Err(e) = go() {
                crate::log(&format!("captura: {e}"));
            }
        });
    });
}

impl Shot {
    /// The chosen piece with what was drawn on it.
    fn piece(&self, sel: Rect) -> Option<Pixels> {
        let gpu = crate::gpu();
        let all = rect(-sel.x, -sel.y, self.img.w / self.scale, self.img.h / self.scale);
        let out = Canvas::offscreen(&gpu, sel.w, sel.h, self.scale, Color::BLACK, |c| {
            c.image(&self.img, all, 1.0);
            c.translate(-sel.x, -sel.y);
            self.marks.iter().for_each(|m| m.draw(c));
            c.pop();
        })
        .ok()?;
        image::read(&gpu, &out.tex).ok()
    }

    fn copy(&self, sel: Rect) {
        let ok = self.piece(sel).is_some_and(|p| clip::put_picture(&p));
        crate::small::note(if ok { "\u{E8C8}" } else { "\u{E783}" }, if ok { "Captura copiada" } else { "No se pudo copiar la captura" });
    }

    fn save(&self, sel: Rect) {
        let Some(p) = self.piece(sel) else { return };
        let Some(dir) = crate::sys::folder(&FOLDERID_Screenshots).or_else(|| Some(crate::sys::folder(&FOLDERID_Pictures)?.join("Capturas"))) else { return };
        let _ = std::fs::create_dir_all(&dir);
        let c = world::clock();
        let file = dir.join(format!("Captura {:04}-{:02}-{:02} {:02}.{:02}.{:02}.png", c.year, c.month, c.day, c.hour, c.minute, c.second));
        match save_pixels(&crate::gpu().wic, &p, &file) {
            Ok(()) => crate::small::note("\u{E74E}", "Guardada en Capturas de pantalla"),
            Err(e) => {
                crate::log(&format!("captura: {e}"));
                crate::small::note("\u{E783}", "No se pudo guardar la captura");
            }
        }
    }

    fn at(&self, x: f32, y: f32) -> Color {
        color_at(&self.px, (x * self.scale) as i32, (y * self.scale) as i32)
    }

    fn pick(&mut self, ui: &mut Ui) {
        let b = ui.c.bounds();
        let a = ui.area(ui::id("all"), b);
        let Some((x, y)) = ui.mouse else { return };
        let s = self.scale;
        loupe(ui, x, y, |i, j| self.at(x + i as f32 / s, y + j as f32 / s));
        if a.clicked {
            let hex = self.at(x, y).to_hex();
            velvet_gfx::controls::copy(&hex);
            window::timer(0, false, move || {
                close();
                crate::small::note("\u{EF3C}", &format!("{hex} copiado"));
            });
        }
    }

    fn cut(&mut self, ui: &mut Ui) {
        let b = ui.c.bounds();
        let a = ui.area(ui::id("all"), b);
        let at = ui.mouse.unwrap_or((-1.0, -1.0));
        let hover = self.windows.iter().find(|w| w.contains(at.0, at.1)).copied().unwrap_or(b);
        if let Some(sel) = self.sel {
            veil(ui, sel, true);
            ui.c.clip(sel);
            self.marks.iter().chain(&self.now).for_each(|m| m.draw(&ui.c));
            ui.c.unclip();
            self.tools(ui, sel);
            let started = self.now.is_some();
            if a.held && (started || sel.contains(ui.press.0, ui.press.1)) && let Some(tool) = self.tool {
                let press = ui.press;
                let color = Color::hex(COLORS[self.color]);
                let m = self.now.get_or_insert_with(|| Mark { tool, color, pts: vec![press] });
                if m.pts.last() != Some(&at) {
                    m.pts.push(at);
                }
            } else if let Some(m) = self.now.take() {
                if m.pts.len() > 1 {
                    self.marks.push(m);
                }
                ui.animate();
            } else if a.held && self.tool.is_none() {
                // Another piece.
                (self.sel, self.from) = (None, Some(ui.press));
                self.marks.clear();
                ui.animate();
            }
            return;
        }
        if a.held {
            let from = *self.from.get_or_insert(ui.press);
            let r = between(from, at);
            let far = r.w.max(r.h) > 5.0;
            veil(ui, if far { r } else { hover }, far);
        } else if let Some(from) = self.from.take() {
            let r = between(from, at).and(b);
            self.sel = Some(snap(if r.w.max(r.h) > 5.0 { r } else { hover }, self.scale));
            ui.animate();
        } else {
            veil(ui, hover, false);
            hint(ui);
        }
    }

    fn tools(&mut self, ui: &mut Ui, sel: Rect) {
        let b = bar_at(sel, ui.c.bounds());
        let Some(act) = toolbar(ui, b, self.tool, self.color, self.marks.is_empty()) else { return };
        match act {
            Act::Tool(t) => self.tool = (self.tool != Some(t)).then_some(t),
            Act::Color(c) => {
                self.color = c;
                self.tool = self.tool.or(Some(Tool::Pen));
            }
            Act::Undo => {
                self.marks.pop();
            }
            Act::Copy => {
                self.copy(sel);
                window::timer(0, false, close);
            }
            Act::Save => {
                self.save(sel);
                window::timer(0, false, close);
            }
            Act::Close => {
                window::timer(0, false, close);
            }
        }
        ui.animate();
    }
}

impl View for Shot {
    fn paint(&mut self, ui: &mut Ui, _: &Window) {
        ui.c.image(&self.img, ui.c.bounds(), 1.0);
        if self.picking { self.pick(ui) } else { self.cut(ui) }
        for (k, ctrl, ..) in ui.keys.clone() {
            match (VIRTUAL_KEY(k), ctrl, self.sel) {
                (VK_ESCAPE, ..) => {
                    window::timer(0, false, close);
                }
                (VK_RETURN, _, Some(s)) | (VK_C, true, Some(s)) => {
                    self.copy(s);
                    window::timer(0, false, close);
                }
                (VK_S, true, Some(s)) => {
                    self.save(s);
                    window::timer(0, false, close);
                }
                (VK_Z, true, _) => {
                    self.marks.pop();
                    ui.animate();
                }
                _ => {}
            }
        }
    }

    fn message(&mut self, win: &Window, msg: u32, w: WPARAM, l: LPARAM) -> Option<isize> {
        match msg {
            WM_ACTIVATE if (w.0 & 0xFFFF) as u32 == WA_INACTIVE && win.is_shown() => {
                window::timer(0, false, close);
                None
            }
            WM_RBUTTONUP => {
                window::timer(0, false, close);
                Some(0)
            }
            WM_SETCURSOR if (l.0 & 0xFFFF) as u32 == HTCLIENT => {
                let hand = win.ui.try_borrow().is_ok_and(|u| u.hand);
                unsafe { SetCursor(LoadCursorW(None, if hand { IDC_HAND } else { IDC_CROSS }).ok()) };
                Some(1)
            }
            _ => None,
        }
    }
}

fn color_at(p: &Pixels, x: i32, y: i32) -> Color {
    let (x, y) = (x.clamp(0, p.w as i32 - 1) as usize, y.clamp(0, p.h as i32 - 1) as usize);
    let i = (y * p.w as usize + x) * 4;
    Color::hex((p.data[i + 2] as u32) << 16 | (p.data[i + 1] as u32) << 8 | p.data[i] as u32)
}

/// Everything but the piece, darker.
fn veil(ui: &Ui, r: Rect, size: bool) {
    let b = ui.c.bounds();
    let dark = Color::BLACK.a(0.46);
    ui.c.fill(rect(0.0, 0.0, b.w, r.y), 0.0, dark);
    ui.c.fill(rect(0.0, r.bottom(), b.w, (b.h - r.bottom()).max(0.0)), 0.0, dark);
    ui.c.fill(rect(0.0, r.y, r.x, r.h), 0.0, dark);
    ui.c.fill(rect(r.right(), r.y, (b.w - r.right()).max(0.0), r.h), 0.0, dark);
    ui.c.stroke(r.inset(-1.0), 0.0, 2.0, Color::WHITE);
    if size {
        let t = format!("{} × {}", (r.w * ui.c.scale).round(), (r.h * ui.c.scale).round());
        let f = Font::ui(12.0).weight(600);
        let w = ui.c.measure(&t, &f, 300.0).0 + 18.0;
        let l = rect(r.x, if r.y > 30.0 { r.y - 30.0 } else { r.y + 8.0 }, w, 23.0);
        ui.c.fill(l, 7.0, Color::hex(0x17181C).a(0.92));
        ui.c.text(&t, l, &f, Color::WHITE, Align::Center, VAlign::Middle);
    }
}

fn hint(ui: &mut Ui) {
    let t = "Arrastra para elegir una zona o haz clic en una ventana";
    let f = Font::ui(13.5).weight(560);
    let w = ui.c.measure(t, &f, 600.0).0 + 36.0;
    let r = rect(ui.c.bounds().cx() - w / 2.0, ui.c.bounds().h - 120.0, w, 40.0);
    ui.c.fill(r, 20.0, Color::hex(0x17181C).a(0.94));
    ui.c.text(t, r, &f, Color::WHITE, Align::Center, VAlign::Middle);
}

enum Act {
    Tool(Tool),
    Color(usize),
    Undo,
    Copy,
    Save,
    Close,
}

const BAR: (f32, f32) = (532.0, 52.0);

/// Under the piece, or inside it when there is no room.
fn bar_at(sel: Rect, all: Rect) -> Rect {
    let y = if sel.bottom() + BAR.1 + 22.0 < all.h { sel.bottom() + 12.0 } else if sel.y > BAR.1 + 46.0 { sel.y - BAR.1 - 38.0 } else { sel.bottom() - BAR.1 - 14.0 };
    rect((sel.cx() - BAR.0 / 2.0).min(all.w - BAR.0 - 10.0).max(10.0), y, BAR.0, BAR.1)
}

fn toolbar(ui: &mut Ui, r: Rect, tool: Option<Tool>, color: usize, clean: bool) -> Option<Act> {
    ui.area(ui::id("bar"), r);
    ui.c.shadow(r, 16.0, 20.0, 6.0, Color::BLACK.a(0.35));
    let ink = Skin::Solid(Skin::GRAPHITE).ink(&mut ui.c, r, 16.0);
    let mut out = None;
    let mut b = r.inset(8.0);
    for (t, g) in TOOLS {
        let c = b.cut_left(38.0);
        if tool == Some(t) {
            ui.c.fill(c.center(34.0, 34.0), 10.0, ink.text.fade(0.18));
        }
        if ui.icon_button(ui::id(("tool", t)), c.center(34.0, 34.0), g, 15.0, ink).clicked {
            out = Some(Act::Tool(t));
        }
    }
    b.cut_left(8.0);
    for (i, c) in COLORS.into_iter().enumerate() {
        let q = b.cut_left(26.0);
        ui.c.circle(q.cx(), q.cy(), 8.0, Color::hex(c));
        if i == color {
            ui.c.ring(q.cx(), q.cy(), 11.0, 1.5, ink.text);
        }
        if ui.pressable(ui::id(("color", i)), q).0.clicked {
            out = Some(Act::Color(i));
        }
    }
    b.cut_left(6.0);
    let faint = velvet_gfx::controls::Ink { text: ink.text.fade(if clean { 0.35 } else { 1.0 }), ..ink };
    if ui.icon_button(ui::id("undo"), b.cut_left(34.0), "\u{E7A7}", 14.0, faint).clicked && !clean {
        out = Some(Act::Undo);
    }
    if ui.icon_button(ui::id("close"), b.cut_right(34.0), "\u{E711}", 13.0, ink).clicked {
        out = Some(Act::Close);
    }
    if ui.button(ui::id("copy"), b.cut_right(78.0).pad(3.0, 0.0), "Copiar", "", velvet_gfx::controls::Kind::Primary, ink) {
        out = Some(Act::Copy);
    }
    if ui.button(ui::id("save"), b.cut_right(84.0).pad(3.0, 0.0), "Guardar", "", velvet_gfx::controls::Kind::Plain, ink) {
        out = Some(Act::Save);
    }
    out
}

/// A round glass with the pixels around the pointer, and the colour of the one in the middle.
fn loupe(ui: &mut Ui, x: f32, y: f32, at: impl Fn(i32, i32) -> Color) {
    const N: i32 = 7;
    const P: f32 = 11.0;
    let k = (N as f32 + 0.5) * P;
    let b = ui.c.bounds();
    let cx = if x + k * 2.0 + 30.0 < b.w { x + k + 22.0 } else { x - k - 22.0 };
    let cy = if y + k * 2.0 + 74.0 < b.h { y + k + 22.0 } else { y - k - 62.0 };
    let r = rect(cx - k, cy - k, k * 2.0, k * 2.0);
    ui.c.shadow(r, k, 22.0, 7.0, Color::BLACK.a(0.4));
    ui.c.layer_round(r, k, 1.0);
    for j in -N..=N {
        for i in -N..=N {
            ui.c.fill(rect(cx + (i as f32 - 0.5) * P, cy + (j as f32 - 0.5) * P, P + 0.4, P + 0.4), 0.0, at(i, j));
        }
    }
    ui.c.unlayer();
    ui.c.ring(cx, cy, k, 4.0, Color::WHITE);
    let now = at(0, 0);
    ui.c.stroke(rect(cx - P / 2.0, cy - P / 2.0, P, P).inset(-1.0), 2.0, 2.0, now.ink());
    let l = rect(cx - 62.0, cy + k + 10.0, 124.0, 32.0);
    ui.c.fill(l, 10.0, Color::hex(0x17181C).a(0.96));
    ui.c.fill(rect(l.x + 8.0, l.y + 8.0, 16.0, 16.0), 5.0, now);
    ui.c.text(&now.to_hex(), rect(l.x + 32.0, l.y, l.w - 36.0, l.h), &Font::new("Cascadia Mono", 13.0, 600), Color::WHITE, Align::Left, VAlign::Middle);
}

pub fn sample(ui: &mut Ui, color: bool) {
    let b = ui.c.bounds();
    if color {
        // Two hills and a sky, in squares.
        let at = |i: i32, j: i32| if j > 3 + i / 3 { Color::hex(0x2F5D50) } else if j > -i / 2 + 1 { Color::hex(0x7FA38A) } else { Color::hex(0xE9B872) };
        return loupe(ui, b.cx() - 110.0, b.cy() - 130.0, at);
    }
    let sel = rect(b.w * 0.16, b.h * 0.14, b.w * 0.68, b.h * 0.56);
    veil(ui, sel, true);
    let m = |tool, c: u32, pts| Mark { tool, color: Color::hex(c), pts };
    m(Tool::Box, COLORS[0], vec![(sel.x + sel.w * 0.56, sel.y + 30.0), (sel.right() - 30.0, sel.cy() + 16.0)]).draw(&ui.c);
    m(Tool::Arrow, COLORS[1], vec![(sel.x + 50.0, sel.bottom() - 40.0), (sel.x + sel.w * 0.52, sel.cy())]).draw(&ui.c);
    let k = (b.w - 20.0).min(BAR.0) / BAR.0;
    let at = rect(b.cx() - BAR.0 / 2.0, sel.bottom() + 12.0, BAR.0, BAR.1);
    ui.c.zoom(k, b.cx(), at.y);
    toolbar(ui, at, Some(Tool::Arrow), 1, false);
    ui.c.pop();
}

#[test]
fn a_piece_falls_on_whole_pixels() {
    let r = snap(between((100.3, 50.2), (20.1, 10.7)), 1.25);
    assert!([r.x, r.y, r.w, r.h].iter().all(|v| ((v * 1.25).round() - v * 1.25).abs() < 1e-3), "{r:?}");
    let all = rect(0.0, 0.0, 1536.0, 864.0);
    for sel in [all, rect(1400.0, 800.0, 100.0, 50.0), rect(0.0, 0.0, 50.0, 50.0)] {
        let b = bar_at(sel, all);
        assert!(b.x >= 0.0 && b.y >= 0.0 && b.right() <= all.w && b.bottom() <= all.h, "{b:?}");
    }
}
