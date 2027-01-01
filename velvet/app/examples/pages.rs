//! VELVET_DATA=... pages.exe outdir [which]   Every page of the window as a picture, without opening it.
use std::cell::RefCell;
use std::path::PathBuf;
use velvet_app::intro::{BAR, Intro};
use velvet_app::{App, Page, kit, mods};
use velvet_gfx::*;
use velvet_shell::world::{self, Topic};
use velvet_shell::{apps, desk, set_gpu};

type Set = fn(&mut App);
const PAGES: &[(&str, (f32, f32), Set, Option<(f32, f32)>)] = &[
    ("fondos", (1220.0, 800.0), |a| a.page = Page::Walls, Some((700.0, 620.0))),
    ("fondos-ajustar", (1220.0, 800.0), |a| { a.page = Page::Walls; a.library.tuning = true }, None),
    ("fondos-chica", (960.0, 620.0), |a| { a.page = Page::Walls; a.library.tuning = false }, None),
    ("widgets", (1220.0, 800.0), |a| a.page = Page::Widgets, Some((420.0, 260.0))),
    ("widgets-fotos", (1220.0, 800.0), |a| a.gallery.group = 4, None),
    ("mods-barra", (1220.0, 1500.0), |a| { a.page = Page::Mods; a.mods.select("wallpaperly.mod.taskbar.styler") }, None),
    ("mods-inicio", (1220.0, 1100.0), |a| a.mods.select("wallpaperly.mod.startmenu.styler"), None),
    ("mods-control", (1220.0, 1100.0), |a| a.mods.select("wallpaperly.mod.controlcenter"), None),
    ("mods-isla", (1220.0, 1250.0), |a| a.mods.select(mods::ISLAND), None),
    ("mods-glassos", (1220.0, 1100.0), |a| { a.page = Page::Themes; a.mods.select("wallpaperly.mod.macos.tahoe") }, None),
    ("mods-explorador", (1220.0, 800.0), |a| { a.page = Page::Mods; a.mods.select("wallpaperly.mod.explorer.backdrop") }, None),
    ("mods-fx", (1220.0, 800.0), |a| a.mods.select("wallpaperly.mod.screenfx"), None),
    ("tool-switcher", (1220.0, 800.0), |a| { a.page = Page::Mods; a.mods.select("velvet.mod.switcher") }, None),
    ("tool-zones", (1220.0, 800.0), |a| { a.page = Page::Mods; a.mods.select("velvet.mod.zones") }, None),
    ("tool-focus", (1220.0, 800.0), |a| { a.page = Page::Mods; a.mods.select("velvet.mod.focus") }, None),
    ("tool-deskmenu", (1220.0, 800.0), |a| { a.page = Page::Mods; a.mods.select("velvet.mod.deskmenu") }, None),
    ("tool-toasts", (1220.0, 800.0), |a| { a.page = Page::Mods; a.mods.select("velvet.mod.toasts") }, None),
    ("tool-osd", (1220.0, 800.0), |a| { a.page = Page::Mods; a.mods.select("velvet.mod.osd") }, None),
    ("tool-cursors", (1220.0, 800.0), |a| { a.page = Page::Mods; a.mods.select("velvet.mod.cursors") }, None),
    ("tool-corners", (1220.0, 800.0), |a| { a.page = Page::Mods; a.mods.select("velvet.mod.corners") }, None),
    ("tool-clipboard", (1220.0, 800.0), |a| { a.page = Page::Mods; a.mods.select("velvet.mod.clipboard") }, None),
    ("tool-capture", (1220.0, 800.0), |a| { a.page = Page::Mods; a.mods.select("velvet.mod.capture") }, None),
    ("tool-color", (1220.0, 800.0), |a| { a.page = Page::Mods; a.mods.select("velvet.mod.color") }, None),
    ("tool-timer", (1220.0, 800.0), |a| { a.page = Page::Mods; a.mods.select("velvet.mod.timer") }, None),
    ("tool-keys", (1220.0, 800.0), |a| { a.page = Page::Mods; a.mods.select("velvet.mod.keys") }, None),
    ("tool-mover", (1220.0, 800.0), |a| { a.page = Page::Mods; a.mods.select("velvet.mod.mover") }, None),
    ("conjuntos", (1220.0, 1500.0), |a| { a.page = Page::Themes; a.mods.select(mods::SETS) }, None),
    ("ajustes-general", (1220.0, 800.0), |a| { a.page = Page::Settings; a.settings.select("General") }, None),
    ("ajustes-pausas", (1220.0, 800.0), |a| a.settings.select("Pausas"), None),
    ("ajustes-bloqueo", (1220.0, 800.0), |a| a.settings.select("Pantalla de bloqueo"), None),
    ("ajustes-novedades", (1220.0, 800.0), |a| a.settings.select("Actualizaciones"), None),
    ("claro-fondos", (1220.0, 800.0), |a| { a.page = Page::Walls; a.store.settings.theme = 1 }, None),
    ("claro-barra", (1220.0, 800.0), |a| { a.page = Page::Mods; a.mods.select("wallpaperly.mod.taskbar.styler") }, None),
    ("claro-ajustes", (1220.0, 800.0), |a| { a.page = Page::Settings; a.settings.select("Acerca de") }, None),
];

struct Run {
    app: App,
    ui: Ui,
    tex: windows::Win32::Graphics::Direct3D11::ID3D11Texture2D,
    list: Vec<usize>,
    frame: u32,
    slow: f32,
    since: std::time::Instant,
}

thread_local! {
    static RUN: RefCell<Option<Run>> = const { RefCell::new(None) };
}

/// The welcome: seconds since it opens, or since its step began.
const INTRO: &[(&str, usize, f32)] = &[
    ("intro-a", 0, 1.3), ("intro-b", 0, 3.5), ("intro-c", 0, 4.9), ("intro-d", 0, 5.15), ("intro-e", 0, 7.2),
    ("intro-1", 1, 3.0), ("intro-2", 2, 4.0), ("intro-3", 3, 4.0), ("intro-4", 4, 3.0), ("intro-5", 5, 3.0),
];

const SCALE: f32 = 1.25;
const FRAMES: u32 = 110;

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let dir = PathBuf::from(&a[1]);
    let which = a.get(2).cloned().unwrap_or_default();
    std::fs::create_dir_all(&dir).unwrap();
    let g = Gpu::new()?;
    set_gpu(&g);
    desk::DETACHED.store(true, std::sync::atomic::Ordering::Relaxed);
    apps::start();
    world::on(Topic::Windows, velvet_app::preview::icons_arrived);
    let mut app = App::new();
    app.alone = true;
    app.intro = None;
    let list: Vec<usize> = (0..PAGES.len() + INTRO.len()).rev().filter(|i| PAGES.get(*i).map_or_else(|| INTRO[*i - PAGES.len()].0, |p| p.0).contains(&which)).collect();
    let tex = g.texture(8, 8, false)?;
    RUN.with(|r| *r.borrow_mut() = Some(Run { app, ui: Ui::new(Canvas::new(&g, SCALE).unwrap()), tex, list, frame: 0, slow: 0.0, since: std::time::Instant::now() }));
    window::timer(12, true, move || {
        let done = RUN.with(|r| {
            let mut r = r.borrow_mut();
            let r = r.as_mut().unwrap();
            let Some(i) = r.list.last().copied() else { return true };
            let intro = i.checked_sub(PAGES.len()).map(|n| INTRO[n]);
            let (name, (w, h), _, mouse) = PAGES.get(i).copied().unwrap_or((intro.map_or("", |i| i.0), (1220.0, 800.0), |_| (), None));
            // Its clock is the painter's: 40 frames are a second.
            let frames = intro.map_or(FRAMES, |i| (i.2 * 40.0) as u32);
            let g = velvet_shell::gpu();
            if r.frame == 0 {
                // The ones before it leave their choices.
                for p in PAGES.iter().take(i + 1) {
                    p.2(&mut r.app);
                }
                if let Some((_, step, _)) = intro {
                    let old = r.app.intro.take();
                    // The step before, so that it arrives moving; its curtain is long open.
                    r.app.intro = Some(old.filter(|_| step > 0).map_or_else(|| if step == 0 { Intro::new() } else { Intro::at(step) }, |mut o| { o.step = step; o }));
                    if step == BAR { r.app.store.change("wallpaperly.mod.taskbar.styler", |m| (m.is_enabled, m.selected_theme) = (true, Some("Cristal".into()))) }

                }
                r.tex = g.texture((w * SCALE) as u32, (h * SCALE) as u32, false).unwrap();
                r.slow = 0.0;
                r.since = std::time::Instant::now();
            }
            if let Some(i) = r.app.intro.as_mut().filter(|i| r.frame == 2 && i.step >= 3) {
                i.set = 2;
            }
            r.ui.mouse = mouse.filter(|_| r.frame > 60);
            let t = std::time::Instant::now();
            r.ui.c.begin(&r.tex, Color::BLACK).unwrap();
            r.ui.begin(1.0 / 40.0);
            r.app.draw(&mut r.ui);
            r.ui.end();
            r.ui.c.end().unwrap();
            if r.frame + 30 > frames && r.frame < frames {
                r.slow += t.elapsed().as_secs_f32() * 1000.0 / 30.0;
            }
            r.frame += 1;
            if r.frame > frames && (intro.is_some_and(|i| i.1 == 0) || r.since.elapsed().as_secs_f32() > 3.0) {
                image::save(&g, &r.tex, &dir.join(format!("{name}.jpg"))).unwrap();
                println!("{name}: {:.1} ms por cuadro", r.slow);
                r.frame = 0;
                r.list.pop();
            }
            false
        });
        if done {
            window::exit()
        }
    });
    let _ = kit::redraw;
    window::run();
    Ok(())
}
