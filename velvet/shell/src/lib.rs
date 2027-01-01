//! Velvet Desktop's background program: wallpapers, bar, menus, island, widgets and mods. One process, one GPU device.
pub mod apps;
pub mod bar;
pub mod control;
pub mod desk;
pub mod desktop;
pub mod explorer;
pub mod extra;
pub mod find;
pub mod fx;
pub mod island;
pub mod keys;
pub mod looks;
pub mod monitors;
pub mod pipe;
pub mod player;
pub mod popup;
pub mod preview;
pub mod program;
pub mod rules;
pub mod sample;
pub mod saver;
pub mod skin;
pub mod small;
pub mod start;
pub mod startup;
pub mod sys;
pub mod taskbar;
pub mod tasks;
pub mod tray;
pub mod under;
pub mod updates;
pub mod walls;
pub mod widget_editor;
pub mod widgets;
pub mod wins;
pub mod world;

use serde_json::{Value, json};
use std::cell::RefCell;
use std::io::Write;
use std::rc::Rc;
use velvet_core::settings::Settings;
use velvet_gfx::{Gpu, window};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows_core::{HSTRING, PCWSTR};
use world::Topic;

thread_local! {
    static GPU: RefCell<Option<Rc<Gpu>>> = const { RefCell::new(None) };
}

pub fn set_gpu(g: &Rc<Gpu>) {
    GPU.with(|x| *x.borrow_mut() = Some(g.clone()));
}

pub fn gpu() -> Rc<Gpu> {
    GPU.with(|g| g.borrow().clone()).expect("the graphics device exists before anything is drawn")
}

/// `velvet.log`, started again when it grows.
pub fn log(s: &str) {
    let p = velvet_core::data_dir().join("velvet.log");
    if std::fs::metadata(&p).is_ok_and(|m| m.len() > 512 * 1024) {
        let _ = std::fs::remove_file(&p);
    }
    let c = world::clock();
    let line = format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02} {s}\n", c.year, c.month, c.day, c.hour, c.minute, c.second);
    eprint!("{line}");
    if let Ok(mut f) = std::fs::File::options().create(true).append(true).open(p) {
        let _ = f.write_all(line.as_bytes());
    }
}

/// Opens a file, folder, address or settings page with whatever Windows uses for it.
pub fn open(what: &str) {
    run(what, "");
}

pub fn run(what: &str, args: &str) {
    let (what, args) = (what.to_owned(), args.to_owned());
    // Slow programs must not hold the interface.
    sys::spawn(move || unsafe {
        let a = HSTRING::from(args);
        let r = ShellExecuteW(None, None, &HSTRING::from(&what), if a.is_empty() { PCWSTR::null() } else { PCWSTR(a.as_ptr()) }, None, SW_SHOWNORMAL);
        if r.0 as usize <= 32 {
            log(&format!("no se pudo abrir {what}"));
        }
    });
}

pub fn run_as_admin(what: &str) {
    let what = what.to_owned();
    sys::spawn(move || unsafe {
        ShellExecuteW(None, windows_core::w!("runas"), &HSTRING::from(&what), None, None, SW_SHOWNORMAL);
    });
}

/// A console tool, without its window.
pub fn run_hidden(what: &str, args: &str) {
    use std::os::windows::process::CommandExt;
    const NO_WINDOW: u32 = 0x0800_0000;
    if let Err(e) = std::process::Command::new(what).raw_arg(args).creation_flags(NO_WINDOW).spawn() {
        log(&format!("{what}: {e}"));
    }
}

/// The app window, on a given page.
pub fn open_app(page: &str) {
    let exe = std::env::current_exe().unwrap_or_default().with_file_name("velvet-app.exe");
    run(&exe.to_string_lossy(), page);
}

/// The next wallpaper of the library on every monitor.
pub fn next_wallpaper() {
    let Some(w) = walls::get() else { return };
    let mut keys: Vec<String> = velvet_core::library::scan(&Settings::load().library()).iter().filter(|w| !w.kind.is_program()).map(|w| w.key()).collect();
    keys.extend(velvet_art::scenes::SCENES.iter().map(|s| format!("scene:{}", s.id)));
    let now = w.current().first().map(|c| c.1.clone()).unwrap_or_default();
    let i = keys.iter().position(|k| *k == now).map_or(0, |i| (i + 1) % keys.len());
    w.set(&keys[i], None);
}

pub fn explorer_restarted() {
    log("El Explorador se ha reiniciado");
}

/// Puts everything of Windows back and ends.
pub fn shutdown() {
    tray::set(false);
    island::stop();
    widgets::stop();
    explorer::stop();
    extra::stop();
    small::stop();
    desktop::stop();
    bar::stop();
    if let Some(w) = walls::get() {
        w.stop();
    }
    window::quit();
}

/// Starts again from zero (the graphics card changed).
pub fn restart() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).arg("--wait").spawn();
    }
    shutdown();
}

/// Orders that arrive through the pipe.
pub fn order(v: Value) -> Value {
    let text = |k: &str| v[k].as_str().unwrap_or("");
    match text("do") {
        "wallpaper" => {
            if let Some(w) = walls::get() {
                w.set(text("key"), v["monitor"].as_str());
            }
        }
        "next" => next_wallpaper(),
        "screensaver" => saver::show(false),
        "open" => match text("what") {
            "start" => window::post(start::toggle),
            // Ours or Windows' own, like the end of the bar.
            "control" => window::post(|| bar::act(&bar::Act::Quick, None, bar::place_of("quick"), skin::Skin::glass(0.8, None))),
            "search" => window::post(desktop::search),
            "clipboard" => window::post(extra::clip::toggle),
            "capture" => window::post(|| extra::shot::open(false)),
            "color" => window::post(|| extra::shot::open(true)),
            "timer" => window::post(extra::timer::toggle),
            other => return json!({ "error": format!("panel desconocido: {other}") }),
        },
        w if w.starts_with("widget") => return widgets::handle(&v),
        "adjust" => {
            if let Some(w) = walls::get() {
                w.apply(false);
            }
        }
        "fx" => {
            use fx::Effect::*;
            let e = [Sword, Hole, Dust][v["n"].as_u64().unwrap_or(0).min(2) as usize];
            window::timer(400, false, move || fx::play(e));
        }
        "pause" => return json!({ "paused": rules::toggle() }),
        "settings" => {
            rules::reload();
            if let Some(w) = walls::get() {
                w.reload_settings();
            }
            tray::set(Settings::load().tray_icon);
            world::notify(Topic::Config);
        }
        "state" => {
            let walls = walls::get().map(|w| w.current()).unwrap_or_default();
            let list: Vec<Value> = walls.iter().map(|(m, k, t)| json!({ "id": m.id, "name": m.name, "primary": m.primary, "wallpaper": k, "title": t })).collect();
            return json!({ "version": velvet_core::VERSION, "monitors": list, "paused": rules::is_paused() });
        }
        "quit" => {
            // After answering.
            window::timer(50, false, shutdown);
        }
        other => return json!({ "error": format!("orden desconocida: {other}") }),
    }
    json!({ "ok": true })
}

/// Everything the program does until it is told to end.
pub fn main_loop() -> velvet_gfx::Result<()> {
    let g = Gpu::new()?;
    set_gpu(&g);
    sys::start();
    walls::Walls::start(&g)?;
    under::start();
    rules::start();
    bar::start();
    keys::start();
    small::start();
    extra::start();
    explorer::start();
    desktop::start();
    // After the desktop: each one goes on top of the one before.
    island::start();
    saver::start();
    widgets::start();
    tray::start(Settings::load().tray_icon && !desk::DETACHED.load(std::sync::atomic::Ordering::Relaxed));
    let music = || {
        if let Some(w) = walls::get() {
            world::need(Topic::Bands, "fondo", w.uses_music());
        }
    };
    window::timer(1500, true, music);
    updates::watch();
    pipe::serve(order);
    window::run();
    window::exit()
}
