//! A stretch of work and its rest, always in sight in a corner.
use super::*;
use std::time::{Duration, Instant};
use velvet_gfx::{Align, Color, Font, VAlign, ui};
use windows::Win32::System::Diagnostics::Debug::MessageBeep;

#[derive(Clone, Copy)]
struct Run {
    rest: bool,
    /// When it ends, or what was left when it was paused.
    ends: Result<Instant, Duration>,
    /// How many stretches of work are done.
    done: u32,
}

impl Run {
    fn left(&self) -> Duration {
        match self.ends {
            Ok(t) => t.saturating_duration_since(Instant::now()),
            Err(d) => d,
        }
    }
}

thread_local! {
    static RUN: Cell<Option<Run>> = const { Cell::new(None) };
    static BEAT: Cell<Option<u64>> = const { Cell::new(None) };
}

/// Work and rest, from "25 y 5 minutos".
fn lengths(theme: &str) -> (Duration, Duration) {
    let mut n = theme.split(' ').filter_map(|w| w.parse::<u64>().ok()).map(|m| Duration::from_secs(m * 60));
    let d = |m: u64| Duration::from_secs(m * 60);
    (n.next().unwrap_or(d(25)), n.next().unwrap_or(d(5)))
}

fn length(m: &Mod, rest: bool) -> Duration {
    let l = lengths(m.theme());
    if rest { l.1 } else { l.0 }
}

fn stop() {
    RUN.set(None);
    if let Some(t) = BEAT.take() {
        window::stop_timer(t);
    }
    popup::close("timer");
}

pub fn apply() {
    if cfg(mods::TIMER).is_none() {
        stop();
    }
}

/// Starts it, or pauses it and goes on.
pub fn toggle() {
    let Some(m) = cfg(mods::TIMER) else { return };
    match RUN.get() {
        Some(r) => RUN.set(Some(Run { ends: r.ends.map_or_else(|d| Ok(Instant::now() + d), |_| Err(r.left())), ..r })),
        None => {
            RUN.set(Some(Run { rest: false, ends: Ok(Instant::now() + length(&m, false)), done: 0 }));
            BEAT.set(Some(window::timer(1000, true, beat)));
            let (x, y) = cursor();
            if let Some(s) = crate::skin::monitor_at(x, y) {
                let place = Place { anchor: rect(s.work.right(), s.work.y, 1.0, 1.0), edge: 1, gap: 14.0 };
                popup::open("timer", place, Skin::of_panel(&m), Box::new(Clock { fixed: None, m }), false);
            }
        }
    }
    popup::redraw("timer");
}

fn beat() {
    if RUN.get().is_some_and(|r| r.ends.is_ok() && r.left().is_zero()) {
        turn();
    }
    popup::redraw("timer");
}

/// From work to rest, or back.
fn turn() {
    let (Some(r), Some(m)) = (RUN.get(), cfg(mods::TIMER)) else { return };
    let rest = !r.rest;
    RUN.set(Some(Run { rest, ends: Ok(Instant::now() + length(&m, rest)), done: r.done + rest as u32 }));
    unsafe {
        let _ = MessageBeep(MB_ICONASTERISK);
    }
    crate::small::note(if rest { "\u{EC32}" } else { "\u{E916}" }, if rest { "Toca descansar" } else { "Vuelta al trabajo" });
}

pub struct Clock {
    fixed: Option<Run>,
    m: Mod,
}

impl Clock {
    pub fn sample(m: &Mod) -> Clock {
        Clock { fixed: Some(Run { rest: false, ends: Err(length(m, false).mul_f32(0.68)), done: 2 }), m: m.clone() }
    }
}

impl Panel for Clock {
    fn size(&mut self, _: &mut Ui) -> (f32, f32) {
        (276.0, 72.0)
    }

    fn paint(&mut self, ui: &mut Ui, r: Rect, skin: &Skin) {
        let Some(run) = self.fixed.or(RUN.get()) else { return };
        let ink = skin.ink(&mut ui.c, r, 24.0);
        let left = run.left().as_secs_f32().ceil();
        let part = left / length(&self.m, run.rest).as_secs_f32();
        let color = if run.rest { Color::hex(0x4FB286) } else { ink.accent };
        let (cx, cy) = (r.x + 36.0, r.cy());
        ui.c.ring(cx, cy, 21.0, 4.5, ink.text.fade(0.14));
        ui.c.arc(cx, cy, 21.0, 0.0, 360.0 * part.clamp(0.0, 0.9999), 4.5, color);
        ui.c.icon(if run.rest { "\u{EC32}" } else { "\u{E916}" }, rect(cx - 10.0, cy - 10.0, 20.0, 20.0), 15.0, ink.text);
        let t = format!("{}:{:02}", left as u32 / 60, left as u32 % 60);
        ui.c.text(&t, rect(r.x + 70.0, r.y + 9.0, 90.0, 32.0), &Font::new("Segoe UI Variable Display", 25.0, 600), ink.text, Align::Left, VAlign::Middle);
        let what = if run.ends.is_err() && self.fixed.is_none() { "En pausa".into() } else if run.rest { "Descanso".into() } else { format!("Trabajo {}", run.done + 1) };
        ui.c.text(&what, rect(r.x + 70.0, r.y + 41.0, 96.0, 18.0), &Font::ui(12.0), ink.soft(), Align::Left, VAlign::Middle);
        let b = |i: f32| rect(r.right() - 110.0 + i * 33.0, r.cy() - 16.0, 32.0, 32.0);
        let paused = run.ends.is_err() && self.fixed.is_none();
        let (p, s, x) = (
            ui.icon_button(ui::id("pause"), b(0.0), if paused { "\u{E768}" } else { "\u{E769}" }, 14.0, ink).clicked,
            ui.icon_button(ui::id("skip"), b(1.0), "\u{E893}", 14.0, ink).clicked,
            ui.icon_button(ui::id("stop"), b(2.0), "\u{E711}", 12.0, ink).clicked,
        );
        if self.fixed.is_none() && (p || s || x) {
            window::timer(0, false, move || {
                if p { toggle() } else if s { turn() } else { stop() }
                popup::redraw("timer");
            });
        }
    }
}

#[test]
fn every_rhythm_of_the_catalogue_is_understood() {
    let all: Vec<(u64, u64)> = mods::info_of(mods::TIMER).unwrap().themes.iter().map(|t| lengths(t)).map(|(a, b)| (a.as_secs() / 60, b.as_secs() / 60)).collect();
    assert_eq!(all, [(25, 5), (50, 10), (15, 3)]);
}
