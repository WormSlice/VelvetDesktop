//! What shows for a moment over everything: the volume, and the shortcuts being pressed.
use super::*;
use crate::sys::audio;
use std::time::Instant;
use velvet_gfx::{Align, Color, Font, VAlign, ui};

// ---------- The volume ----------

thread_local! {
    static NOW: Cell<(f32, bool)> = const { Cell::new((0.0, false)) };
    /// Keys repeat faster than Windows tells the new volume.
    static LAST: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// `step` 0 mutes or unmutes.
pub fn volume(step: f32) {
    let (mut v, mut muted) = if LAST.get().is_some_and(|t| t.elapsed().as_millis() < 700) { NOW.get() } else { world::read(|d| (d.pc.volume, d.pc.muted)) };
    LAST.set(Some(Instant::now()));
    if step == 0.0 {
        muted = !muted;
        audio::set_mute(muted);
    } else {
        v = ((v + step) * 50.0).round().clamp(0.0, 50.0) / 50.0;
        muted = false;
        audio::set_volume(v);
    }
    NOW.set((v, muted));
    let Some(m) = cfg(mods::OSD) else { return };
    if popup::is_open("osd") {
        popup::redraw("osd");
    } else {
        let edge = match m.theme() {
            "Vertical" => 0,
            "Píldora" => 3,
            _ => 4,
        };
        on_screen("osd", edge, Skin::of_panel(&m), Box::new(Level { theme: m.theme().into(), fixed: None }), false);
    }
    close_later("osd", 1400);
}

pub struct Level {
    theme: String,
    fixed: Option<(f32, bool)>,
}

impl Level {
    pub fn new(m: &Mod, v: f32, muted: bool) -> Level {
        Level { theme: m.theme().into(), fixed: Some((v, muted)) }
    }
}

impl Panel for Level {
    fn size(&mut self, _: &mut Ui) -> (f32, f32) {
        match self.theme.as_str() {
            "Vertical" => (58.0, 232.0),
            "Círculo" => (168.0, 168.0),
            "Número" => (236.0, 132.0),
            _ => (300.0, 50.0),
        }
    }

    fn paint(&mut self, ui: &mut Ui, r: Rect, skin: &Skin) {
        let (v, muted) = self.fixed.unwrap_or(NOW.get());
        let ink = skin.ink(&mut ui.c, r, if self.theme == "Número" { 30.0 } else { r.w.min(r.h) / 2.0 });
        let t = ui.spring(ui::id("level"), if muted { 0.0 } else { v }, 0.22, 1.0).clamp(0.0, 1.0);
        let g = if muted || v <= 0.0 { "\u{E74F}" } else if v < 0.34 { "\u{E993}" } else if v < 0.67 { "\u{E994}" } else { "\u{E995}" };
        let n = format!("{}", (v * 100.0).round());
        let track = ink.text.fade(0.15);
        let fill = if muted { ink.text.fade(0.4) } else { ink.accent };
        match self.theme.as_str() {
            "Vertical" => {
                let b = rect(r.cx() - 7.0, r.y + 46.0, 14.0, r.h - 98.0);
                ui.c.fill(b, 7.0, track);
                let h = (b.h * t).max(14.0);
                ui.c.fill(rect(b.x, b.bottom() - h, b.w, h), 7.0, fill);
                ui.c.text(&n, rect(r.x, r.y + 14.0, r.w, 24.0), &Font::ui(14.0).weight(650), ink.text, Align::Center, VAlign::Middle);
                ui.c.icon(g, rect(r.x, r.bottom() - 44.0, r.w, 28.0), 18.0, ink.text);
            }
            "Círculo" => {
                // A gauge open at the bottom.
                let k = 62.0;
                ui.c.arc(r.cx(), r.cy(), k, 225.0, 270.0, 9.0, track);
                if t > 0.003 {
                    ui.c.arc(r.cx(), r.cy(), k, 225.0, 270.0 * t, 9.0, fill);
                }
                ui.c.text(&n, rect(r.x, r.cy() - 26.0, r.w, 46.0), &Font::new("Segoe UI Variable Display", 38.0, 600), ink.text, Align::Center, VAlign::Middle);
                ui.c.icon(g, rect(r.x, r.cy() + 34.0, r.w, 24.0), 16.0, ink.soft());
            }
            "Número" => {
                ui.c.text(if muted { "—" } else { &n }, rect(r.x, r.y + 6.0, r.w, 92.0), &Font::new("Bahnschrift", 82.0, 300).stretch(3), ink.text, Align::Center, VAlign::Middle);
                let b = rect(r.x + 26.0, r.bottom() - 26.0, r.w - 52.0, 4.0);
                ui.c.fill(b, 2.0, track);
                ui.c.fill(Rect { w: (b.w * t).max(4.0), ..b }, 2.0, fill);
            }
            _ => {
                ui.c.icon(g, rect(r.x + 14.0, r.y, 26.0, r.h), 18.0, ink.text);
                let b = rect(r.x + 54.0, r.cy() - 4.0, r.w - 116.0, 8.0);
                ui.c.fill(b, 4.0, track);
                ui.c.fill(Rect { w: (b.w * t).max(8.0), ..b }, 4.0, fill);
                ui.c.text(&n, rect(b.right() + 8.0, r.y, 36.0, r.h), &Font::ui(14.0).weight(650), ink.text, Align::Right, VAlign::Middle);
            }
        }
    }
}

// ---------- The keys ----------

thread_local! {
    static COMBO: RefCell<Vec<&'static str>> = const { RefCell::new(vec![]) };
}

const LETTERS: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// Name of a key that says nothing of what is being written, and whether it shows on its own.
fn name_of(vk: VIRTUAL_KEY) -> Option<(&'static str, bool)> {
    const F: [&str; 12] = ["F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12"];
    Some(match vk {
        VK_ESCAPE => ("Esc", true),
        VK_TAB => ("Tab", true),
        VK_RETURN => ("Intro", false),
        VK_SPACE => ("Espacio", false),
        VK_BACK => ("Retroceso", false),
        VK_DELETE => ("Supr", true),
        VK_HOME => ("Inicio", true),
        VK_END => ("Fin", true),
        VK_PRIOR => ("Re Pág", true),
        VK_NEXT => ("Av Pág", true),
        VK_SNAPSHOT => ("Impr", true),
        VK_LEFT => ("←", false),
        VK_RIGHT => ("→", false),
        VK_UP => ("↑", false),
        VK_DOWN => ("↓", false),
        VK_OEM_PLUS => ("+", false),
        VK_OEM_MINUS => ("-", false),
        VK_OEM_COMMA => (",", false),
        VK_OEM_PERIOD => (".", false),
        v if (VK_F1.0..=VK_F12.0).contains(&v.0) => (F[(v.0 - VK_F1.0) as usize], true),
        v => (LETTERS.find(char::from_u32(v.0 as u32)?).map(|i| &LETTERS[i..i + 1])?, false),
    })
}

/// What to show, or nothing: letters alone, capitals and the symbols of AltGr are writing.
fn combo(vk: VIRTUAL_KEY, win: bool, ctrl: bool, alt: bool, alt_gr: bool, shift: bool) -> Option<Vec<&'static str>> {
    let (name, alone) = name_of(vk)?;
    if alt_gr || !(alone || win || ctrl || alt) {
        return None;
    }
    let mut v: Vec<&'static str> = [(win, "Win"), (ctrl, "Ctrl"), (alt, "Alt"), (shift, "Mayús")].into_iter().filter(|m| m.0).map(|m| m.1).collect();
    v.push(name);
    Some(v)
}

/// Inside the hook.
pub fn pressed(vk: VIRTUAL_KEY, win: bool) {
    if let Some(c) = combo(vk, win, down(VK_CONTROL), down(VK_MENU), down(VK_RMENU), down(VK_SHIFT)) {
        post(move || show(c));
    }
}

fn show(c: Vec<&'static str>) {
    let Some(m) = cfg(mods::KEYS) else { return };
    COMBO.with(|x| *x.borrow_mut() = c);
    if popup::is_open("keys") {
        popup::redraw("keys");
    } else {
        on_screen("keys", 3, Skin::of_panel(&m), Box::new(Keys(None)), false);
    }
    close_later("keys", 1500);
}

pub struct Keys(Option<Vec<&'static str>>);

const CAP: Font = Font::ui(19.0).weight(620);

impl Keys {
    pub fn sample(_: &Mod) -> Keys {
        Keys(Some(vec!["Ctrl", "Mayús", "T"]))
    }
    fn now(&self) -> Vec<&'static str> {
        self.0.clone().unwrap_or_else(|| COMBO.with(|c| c.borrow().clone()))
    }
    fn width(ui: &Ui, k: &str) -> f32 {
        (ui.c.measure(k, &CAP, 300.0).0 + 30.0).max(52.0)
    }
}

impl Panel for Keys {
    fn size(&mut self, ui: &mut Ui) -> (f32, f32) {
        (self.now().iter().map(|k| Self::width(ui, k) + 8.0).sum::<f32>() + 20.0, 80.0)
    }

    fn paint(&mut self, ui: &mut Ui, r: Rect, skin: &Skin) {
        let ink = skin.ink(&mut ui.c, r, 24.0);
        let mut x = r.x + 14.0;
        for k in self.now() {
            let c = rect(x, r.y + 14.0, Self::width(ui, k), 52.0);
            ui.c.fill(c, 13.0, ink.text.fade(0.28));
            ui.c.fill(Rect { h: c.h - 4.0, ..c }, 13.0, if ink.on_dark() { Color::hex(0x2A2C32) } else { Color::hex(0xFCFCFB) });
            ui.c.text(k, Rect { h: c.h - 4.0, ..c }, &CAP, ink.text, Align::Center, VAlign::Middle);
            x += c.w + 8.0;
        }
    }
}

#[test]
fn what_is_written_never_shows() {
    let c = |vk, win, ctrl, alt, gr, shift| combo(vk, win, ctrl, alt, gr, shift);
    assert_eq!(c(VK_A, false, false, false, false, false), None);
    assert_eq!(c(VK_A, false, false, false, false, true), None);
    // AltGr is Ctrl and Alt at once: @ on a Spanish keyboard.
    assert_eq!(c(VK_2, false, true, true, true, false), None);
    assert_eq!(c(VK_RETURN, false, false, false, false, false), None);
    assert_eq!(c(VK_T, false, true, false, false, true), Some(vec!["Ctrl", "Mayús", "T"]));
    assert_eq!(c(VK_F5, false, false, false, false, false), Some(vec!["F5"]));
}
