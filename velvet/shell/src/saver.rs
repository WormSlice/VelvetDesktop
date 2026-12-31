//! The screensaver, and the still pictures Windows shows on the lock screen and when Velvet is closed.
use crate::skin;
use crate::world::{self, Topic};
use crate::{monitors, monitors::Monitor, rules, walls};
use serde::Deserialize;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;
use velvet_core::adjust::Adjust;
use velvet_core::layout::{self, Entry};
use velvet_core::settings::Settings;
use velvet_gfx::window::{self, Kind, View, Window};
use velvet_gfx::{Align, Canvas, Color, Font, Image, Rect, Ui, VAlign, canvas::Paint, image, rect};
use windows::Win32::Foundation::*;
use windows::Win32::System::Power::*;
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::HSTRING;

/// Seconds of warning, with the screen going dark: any touch stops it.
const WARNING: f32 = 10.0;

struct Live {
    windows: Vec<Rc<Window>>,
    since: Instant,
    /// Last touch when it began: when it changes, someone is back.
    touch: u32,
    warned: bool,
}

thread_local! {
    static LIVE: RefCell<Option<Live>> = const { RefCell::new(None) };
    static LEAVING: Cell<bool> = const { Cell::new(false) };
    static PICTURED: RefCell<String> = const { RefCell::new(String::new()) };
}

fn last_touch() -> u32 {
    let mut i = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe {
        let _ = GetLastInputInfo(&mut i);
    }
    i.dwTime
}

/// A film, a call or a presentation asked Windows to keep the screen on.
fn screen_in_use() -> bool {
    let mut s = 0u32;
    let ok = unsafe { CallNtPowerInformation(SystemExecutionState, None, 0, Some(&mut s as *mut _ as _), 4) };
    ok.is_ok() && s & ES_DISPLAY_REQUIRED.0 != 0
}

pub fn start() {
    window::timer(5000, true, || {
        let s = Settings::load();
        let idle = unsafe { GetTickCount() }.wrapping_sub(last_touch());
        if s.screensaver_idle <= 0 || idle < s.screensaver_idle as u32 * 60_000 || is_on() || rules::is_locked() {
            return;
        }
        let music = s.screensaver_audio_check && world::read(|d| d.music.playing);
        if !music && !screen_in_use() && crate::tasks::fullscreen().is_none() {
            show(s.screensaver_fade);
        }
    });
    world::on(Topic::Config, || {
        PICTURED.with(|p| p.borrow_mut().clear());
        pictures();
    });
}

pub fn is_on() -> bool {
    LIVE.with(|l| l.borrow().is_some())
}

/// Shows it now. `warn` darkens the screen for some seconds first.
pub fn show(warn: bool) {
    if is_on() {
        return;
    }
    crate::popup::close_all();
    let s = Settings::load();
    if s.screensaver_type == 1 && let Some(w) = walls::get() {
        *w.instead.borrow_mut() = Some((s.screensaver_arrangement, own_layout(s.screensaver_arrangement)));
        w.apply(false);
    }
    rules::set_screensaver(true);
    let kind = Kind::Overlay { topmost: true, activate: false, click_through: false };
    let since = Instant::now();
    let windows = monitors::all()
        .into_iter()
        .filter_map(|m| {
            let view = Saver { mon: m.clone(), since, warn, black: false };
            Window::new(&crate::gpu(), "Salvapantallas de Velvet", kind, m.rect, Box::new(view)).inspect(|w| w.show(false)).ok()
        })
        .collect();
    LEAVING.set(false);
    LIVE.with(|l| *l.borrow_mut() = Some(Live { windows, since, touch: last_touch(), warned: warn }));
    watch();
}

/// The wallpapers chosen only for the screensaver.
fn own_layout(arrangement: i32) -> Vec<Entry> {
    #[derive(Deserialize, Default)]
    #[serde(default, rename_all = "PascalCase")]
    struct Set {
        layout: i32,
        wallpapers: Vec<Entry>,
    }
    let all: Vec<Set> = velvet_core::load(layout::SCREENSAVER);
    all.into_iter().find(|s| s.layout == arrangement).map(|s| s.wallpapers).unwrap_or_default()
}

fn watch() {
    window::timer(60, false, || {
        if !is_on() {
            return;
        }
        let back = LIVE.with(|l| l.borrow().as_ref().is_some_and(|l| l.touch != last_touch()));
        if back { hide() } else { watch() }
    });
}

pub fn hide() {
    if LEAVING.replace(true) {
        return;
    }
    let s = Settings::load();
    let shown = LIVE.with(|l| l.borrow().as_ref().map_or(0.0, |l| l.since.elapsed().as_secs_f32() - if l.warned { WARNING } else { 0.0 }));
    if s.screensaver_lock && shown > s.screensaver_grace as f32 && unsafe { LockWorkStation() }.is_ok() {
        // The desktop is not seen before the lock screen covers it.
        return wait_for_lock(Instant::now(), s.screensaver_lock_wait as f32);
    }
    close();
}

fn wait_for_lock(from: Instant, max: f32) {
    window::timer(100, false, move || if rules::is_locked() || from.elapsed().as_secs_f32() > max { close() } else { wait_for_lock(from, max) });
}

fn close() {
    let Some(l) = LIVE.with(|l| l.borrow_mut().take()) else { return };
    for w in l.windows {
        w.leave((0.0, 0.0), 1.0, 0.35);
    }
    rules::set_screensaver(false);
    if let Some(w) = walls::get()
        && w.instead.borrow_mut().take().is_some()
    {
        w.apply(false);
    }
}

struct Saver {
    mon: Monitor,
    since: Instant,
    warn: bool,
    black: bool,
}

impl View for Saver {
    fn paint(&mut self, ui: &mut Ui, _: &Window) {
        let full = ui.c.bounds();
        let t = self.since.elapsed().as_secs_f32();
        let t = if self.warn { t - WARNING } else { t };
        if t < 0.0 {
            ui.c.fill(full, 0.0, Color::BLACK.a((1.0 + t / WARNING).clamp(0.0, 1.0)));
            return ui.animate();
        }
        ui.c.fill(full, 0.0, Color::BLACK.a(if self.warn { 1.0 } else { (t / 0.5).min(1.0) }));
        let pic = if self.black { None } else { walls::get().and_then(|w| w.picture_at(&self.mon)).and_then(|p| Image::wrap(&crate::gpu(), p).ok()) };
        let k = ((t - 0.4) / 1.4).clamp(0.0, 1.0);
        if let Some(p) = pic {
            ui.c.image(&p, full, k);
        }
        clock(ui, full, k, t);
        // As smooth as the wallpaper itself: it is what moves.
        if k < 1.0 { ui.animate() } else { ui.after(1.0 / 60.0) }
    }

    fn message(&mut self, _: &Window, msg: u32, _: WPARAM, _: LPARAM) -> Option<isize> {
        (msg == WM_SETCURSOR).then(|| {
            unsafe { SetCursor(None) };
            1
        })
    }

    fn close(&mut self, _: &Window) -> bool {
        false
    }
}

/// The hour in a corner. It walks slowly so it never marks the screen.
fn clock(ui: &mut Ui, r: Rect, k: f32, t: f32) {
    let c = world::clock();
    let big = Font::new("Segoe UI Variable Display", r.h * 0.17, 300);
    let small = Font::new("Segoe UI Variable Display", r.h * 0.026, 400);
    let (dx, dy) = ((t * 0.011).sin() * r.w * 0.02, (t * 0.017).cos() * r.h * 0.02);
    let (x, y) = (r.w * 0.06 + dx, r.h * 0.70 + dy);
    ui.c.fill(rect(0.0, r.h * 0.5, r.w, r.h * 0.5), 0.0, Paint::down(rect(0.0, r.h * 0.5, r.w, r.h * 0.5), Color::BLACK.a(0.0), Color::BLACK.a(0.42 * k)));
    ui.c.label(&format!("{}:{:02}", c.hour, c.minute), x, y, &big, Color::WHITE.a(k), Align::Left);
    ui.c.label(&format!("{}, {} de {}", c.weekday_name(), c.day, c.month_name()), x + r.h * 0.012, y + r.h * 0.205, &small, Color::WHITE.a(0.85 * k), Align::Left);
}

// ---------- Windows' own pictures ----------

/// What 1.x kept for the lock screen. Its clock and meters are gone: on a still picture they showed old values.
#[derive(Deserialize, Clone)]
#[serde(default, rename_all = "PascalCase")]
pub struct Words {
    pub accent_color_hex: String,
    pub overall_scale: f32,
    pub quote_enabled: bool,
    pub quote_text: String,
    pub quote_author: String,
    /// Along the top, middle or bottom: 0..2 top, 3 centre, 4..6 bottom.
    pub quote_position: usize,
}

impl Words {
    pub fn of(s: &Settings) -> Words {
        s.lock_screen_widgets.as_deref().and_then(|j| serde_json::from_str(j).ok()).unwrap_or_default()
    }
}

impl Default for Words {
    fn default() -> Self {
        Words { accent_color_hex: "#38BDF8".into(), overall_scale: 1.0, quote_enabled: false, quote_text: String::new(), quote_author: String::new(), quote_position: 5 }
    }
}

/// Gives the wallpaper of the main screen to Windows, if the person wants it.
pub fn pictures() {
    let s = Settings::load();
    if (!s.lock_screen_auto && !s.desktop_auto) || crate::desk::DETACHED.load(std::sync::atomic::Ordering::Relaxed) || is_on() {
        return;
    }
    let Some(w) = walls::get() else { return };
    let Some((mon, key, _)) = w.current().into_iter().find(|c| c.0.primary) else { return };
    if key.is_empty() || PICTURED.with(|p| p.replace(key.clone())) == key {
        return;
    }
    let dir = velvet_core::data_dir().join("pictures");
    let _ = std::fs::create_dir_all(&dir);
    // Windows keeps the picture of a file name it already knows: two take turns.
    let n = unsafe { GetTickCount() } / 1000 % 2;
    if s.desktop_auto && let Some(p) = w.still(&mon, Adjust::default()) {
        let f = dir.join(format!("desktop{n}.jpg"));
        if image::save(&crate::gpu(), &p.tex, &f).is_ok() {
            crate::sys::spawn(move || unsafe {
                let mut name: Vec<u16> = f.to_string_lossy().encode_utf16().chain([0]).collect();
                let _ = SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, Some(name.as_mut_ptr() as _), SPIF_UPDATEINIFILE);
            });
        }
    }
    if s.lock_screen_auto {
        let words = Words::of(&s);
        if let Some(p) = lock_picture(&w, &mon, s.lock_screen_blend, &words) {
            let f = dir.join(format!("lock{n}.jpg"));
            if image::save(&crate::gpu(), &p.tex, &f).is_ok() {
                crate::sys::spawn(move || {
                    use windows::Storage::StorageFile;
                    use windows::System::UserProfile::LockScreen;
                    let r = StorageFile::GetFileFromPathAsync(&HSTRING::from(f.as_os_str())).and_then(|o| o.join()).and_then(|f| LockScreen::SetImageFileAsync(&f)).and_then(|o| o.join());
                    if let Err(e) = r {
                        crate::log(&format!("pantalla de bloqueo: {e}"));
                    }
                });
            }
        }
    }
}

fn lock_picture(w: &walls::Walls, mon: &Monitor, blend: i32, words: &Words) -> Option<Image> {
    let p = w.still(
        mon,
        match blend {
            1 => Adjust { blur: 1.0, ..Default::default() },
            2 => Adjust { brightness: -0.28, contrast: 0.08, ..Default::default() },
            _ => Adjust::default(),
        },
    )?;
    let r = rect(0.0, 0.0, mon.rect.w, mon.rect.h);
    Canvas::offscreen(&crate::gpu(), r.w, r.h, 1.0, Color::BLACK, |c| {
        c.image(&p, r, 1.0);
        lock_words(c, r, blend, words);
    })
    .ok()
}

/// What goes over the picture of the lock screen.
pub fn lock_words(c: &Canvas, r: Rect, blend: i32, words: &Words) {
    if blend == 3 {
        c.fill(r, 0.0, Paint::Radial((r.cx(), r.cy()), (r.w * 0.75, r.h * 0.85), vec![(0.35, Color::BLACK.a(0.0)), (1.0, Color::BLACK.a(0.72))]));
    }
    if !words.quote_enabled || words.quote_text.trim().is_empty() {
        return;
    }
    let k = r.h / 1080.0 * words.overall_scale.clamp(0.5, 2.5);
    let f = Font::new("Segoe UI Variable Display", 30.0 * k, 400).wrap();
    let (a, x) = match words.quote_position {
        0 | 4 => (Align::Left, r.w * 0.06),
        2 | 6 => (Align::Right, r.w * 0.34),
        _ => (Align::Center, r.w * 0.2),
    };
    let y = match words.quote_position {
        0..=2 => r.h * 0.08,
        3 => r.h * 0.46,
        _ => r.h * 0.76,
    };
    let b = rect(r.x + x, r.y + y, r.w * 0.6, r.h * 0.16);
    let h = c.measure(&words.quote_text, &f, b.w).1;
    c.text(&words.quote_text, b, &f, Color::WHITE, a, VAlign::Top);
    let accent = Color::parse(&words.accent_color_hex).unwrap_or_else(skin::accent);
    c.text(&words.quote_author, b.shift(0.0, h + 10.0 * k), &Font::ui(20.0 * k).weight(600), accent, a, VAlign::Top);
}
