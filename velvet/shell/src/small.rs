//! The small mods: always on top, the shortcut guide, keeping the PC awake, and the notes they show.
use crate::popup::{self, Panel, Place};
use crate::skin::{self, Skin};
use crate::world::{self, Topic};
use crate::{bar, keys, wins};
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::atomic::Ordering::Relaxed;
use velvet_core::mods::{self, Mod};
use velvet_gfx::window;
use velvet_gfx::{Align, Color, Font, Rect, Ui, VAlign, rect};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Power::*;
use windows::Win32::UI::WindowsAndMessaging::*;

thread_local! {
    static TOP: RefCell<HashSet<isize>> = Default::default();
    static NOTE: RefCell<Option<u64>> = const { RefCell::new(None) };
}

pub fn start() {
    apply();
    world::on(Topic::Config, apply);
}

pub fn stop() {
    release_all();
    unsafe { SetThreadExecutionState(ES_CONTINUOUS) };
}

fn apply() {
    let all = mods::load();
    let get = |id: &str| all.iter().find(|m| m.id == id).filter(|m| m.is_enabled);
    let full = get(mods::DESKTOP).or(get(mods::GLASSOS)).is_some();
    let start = get(mods::START).is_some();
    let control = get(mods::CONTROL).is_some();
    keys::START.store(start || full, Relaxed);
    keys::CONTROL.store(control || full, Relaxed);
    keys::GUIDE.store(get(mods::GUIDE).is_some(), Relaxed);
    keys::OWN_BAR.store(get(mods::TASKBAR).is_some() || full, Relaxed);
    let bits = get(mods::ON_TOP).is_some() as u32 | get(mods::SCREENFX).map_or(0, |m| if m.theme().contains("F1") { 8 } else { 2 }) | (full as u32) << 2 | crate::extra::hotkeys(&all);
    if keys::WANTED.swap(bits, Relaxed) != bits {
        keys::wanted_changed();
    }
    if bits & 1 == 0 {
        release_all();
    }
    bar::ON_START.with(|f| *f.borrow_mut() = start.then(|| Rc::new(crate::start::toggle) as Rc<dyn Fn()>));
    bar::ON_QUICK.with(|f| *f.borrow_mut() = control.then(|| Rc::new(crate::control::toggle) as Rc<dyn Fn(Place)>));
    awake(get(mods::AWAKE));
}

fn awake(m: Option<&Mod>) {
    let state = match m {
        None => ES_CONTINUOUS,
        Some(m) if m.theme().contains("pantalla") => ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED,
        Some(_) => ES_CONTINUOUS | ES_SYSTEM_REQUIRED,
    };
    unsafe { SetThreadExecutionState(state) };
}

pub fn hotkey(id: i32) {
    match id {
        1 => on_top(),
        31 => crate::desktop::search(),
        41 => crate::extra::shot::open(true),
        42 => crate::extra::timer::toggle(),
        43 => crate::extra::dim::toggle(),
        11..=13 | 21..=23 => {
            use crate::fx::Effect::*;
            crate::fx::play([Sword, Hole, Dust][(id % 10 - 1) as usize]);
        }
        _ => {}
    }
}

fn set_top(h: HWND, on: bool) {
    unsafe {
        let _ = SetWindowPos(h, Some(if on { HWND_TOPMOST } else { HWND_NOTOPMOST }), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
}

fn on_top() {
    let h = unsafe { GetForegroundWindow() };
    if h.is_invalid() || matches!(wins::class_of(h).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "VelvetWindow") {
        return;
    }
    let on = unsafe { GetWindowLongW(h, GWL_EXSTYLE) } as u32 & WS_EX_TOPMOST.0 == 0;
    set_top(h, on);
    TOP.with(|t| if on { t.borrow_mut().insert(h.0 as isize) } else { t.borrow_mut().remove(&(h.0 as isize)) });
    note("\u{E718}", if on { "Siempre visible" } else { "Ya no está siempre visible" });
}

fn release_all() {
    for h in TOP.with(|t| t.take()) {
        let h = HWND(h as _);
        if unsafe { IsWindow(Some(h)).as_bool() } {
            set_top(h, false);
        }
    }
}

pub struct Note(pub &'static str, pub String);

impl Panel for Note {
    fn size(&mut self, ui: &mut Ui) -> (f32, f32) {
        (ui.c.measure(&self.1, &Font::ui(14.0).weight(560), 600.0).0 + 66.0, 46.0)
    }
    fn paint(&mut self, ui: &mut Ui, r: Rect, skin: &Skin) {
        let ink = skin.panel(&mut ui.c, r, 23.0);
        ui.c.icon(self.0, rect(r.x + 16.0, r.y, 20.0, r.h), 16.0, ink);
        ui.c.text(&self.1, rect(r.x + 44.0, r.y, r.w - 50.0, r.h), &Font::ui(14.0).weight(560), ink, Align::Left, VAlign::Middle);
    }
}

/// A short message at the top of the screen, gone after a moment.
pub fn note(glyph: &'static str, text: &str) {
    let Some(m) = crate::monitors::all().into_iter().find(|m| m.primary) else { return };
    let place = Place { anchor: rect(m.work.cx(), m.work.y, 1.0, 1.0), edge: 1, gap: 34.0 };
    popup::open("note", place, Skin::glass(0.8, None), Box::new(Note(glyph, text.into())), false);
    let t = window::timer(1500, false, || popup::close("note"));
    if let Some(old) = NOTE.with(|n| n.borrow_mut().replace(t)) {
        window::stop_timer(old);
    }
}

// ---------- The guide ----------

const GUIDE: [(&str, &[(&str, &str)]); 4] = [
    ("Ventanas", &[("Win ←", "Ajustar a un lado"), ("Win Z", "Diseños de ajuste"), ("Alt Tab", "Cambiar de ventana"), ("Win Tab", "Vista de tareas"), ("Win D", "Mostrar el escritorio"), ("Win M", "Minimizar todo"), ("Win Ctrl T", "Siempre visible")]),
    ("Escritorios y archivos", &[("Win Ctrl D", "Nuevo escritorio"), ("Win Ctrl →", "Cambiar de escritorio"), ("Win Ctrl F4", "Cerrar el escritorio"), ("Win E", "Explorador de archivos"), ("Win R", "Ejecutar"), ("Win X", "Menú rápido")]),
    ("Sistema", &[("Win I", "Configuración"), ("Win A", "Centro de control"), ("Win N", "Avisos y calendario"), ("Win L", "Bloquear"), ("Ctrl Mayús Esc", "Administrador de tareas"), ("Win P", "Proyectar"), ("Win K", "Transmitir")]),
    ("Texto y capturas", &[("Win Mayús S", "Recortar la pantalla"), ("Win Impr", "Captura completa"), ("Win V", "Portapapeles"), ("Win .", "Emojis y símbolos"), ("Win H", "Dictar"), ("Win G", "Barra de juegos")]),
];

pub struct Guide;

impl Panel for Guide {
    fn size(&mut self, _: &mut Ui) -> (f32, f32) {
        (1080.0, 404.0)
    }
    fn paint(&mut self, ui: &mut Ui, r: Rect, skin: &Skin) {
        let ink = skin.ink(&mut ui.c, r, 26.0);
        let b = r.inset(30.0);
        ui.c.label("Atajos de teclado", b.x, b.y - 4.0, &Font::new("Segoe UI Variable Display", 22.0, 650), ink.text, Align::Left);
        ui.c.text("Suelta la tecla Windows para cerrar", rect(b.x, b.y, b.w, 24.0), &Font::ui(13.0), ink.soft(), Align::Right, VAlign::Middle);
        let w = b.w / 4.0;
        for (i, (title, rows)) in GUIDE.iter().enumerate() {
            let x = b.x + i as f32 * w;
            let mut y = b.y + 48.0;
            ui.c.label(title, x, y, &Font::ui(13.0).weight(650), ink.accent, Align::Left);
            y += 30.0;
            for (keys, what) in rows.iter() {
                let mut kx = x;
                for k in keys.split(' ') {
                    let kw = ui.c.measure(k, &Font::ui(12.0).weight(560), 200.0).0.max(9.0) + 13.0;
                    let c = rect(kx, y, kw, 23.0);
                    ui.c.fill(c, 6.0, ink.text.fade(0.13));
                    ui.c.fill(rect(c.x + 1.0, c.bottom() - 2.0, c.w - 2.0, 1.0), 0.5, Color::BLACK.a(0.25));
                    ui.c.text(k, c, &Font::ui(12.0).weight(560), ink.text, Align::Center, VAlign::Middle);
                    kx += kw + 4.0;
                }
                ui.c.text(what, rect(kx + 6.0, y, x + w - kx - 14.0, 23.0), &Font::ui(12.5), ink.text.fade(0.86), Align::Left, VAlign::Middle);
                y += 37.0;
            }
        }
    }
}

pub fn guide(on: bool) {
    if !on {
        return popup::close("guide");
    }
    let mut p = windows::Win32::Foundation::POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    let Some(m) = skin::monitor_at(p.x as f32, p.y as f32) else { return };
    let place = Place { anchor: rect(m.work.cx(), m.work.cy() - 230.0 * m.scale, 1.0, 1.0), edge: 1, gap: 0.0 };
    popup::open("guide", place, Skin::glass(0.85, None), Box::new(Guide), false);
}
