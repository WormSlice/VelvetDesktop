//! cargo run -p velvet-shell --example desktops -- outdir wallpaper.jpg [name [opacity]]   GlassOS and Escritorio Velvet as pictures.
use std::path::PathBuf;
use velvet_core::mods::{DESKTOP, GLASSOS, Mod};
use velvet_gfx::{Gpu, Image, image, rect, ui, window};
use velvet_shell::desktop::{Dock, Grid, Style, Top, entries};
use velvet_shell::control::{self, Control};
use velvet_shell::desktop::views::{Overview, Shown, Tile, Today};
use velvet_shell::popup::{self, Menu};
use velvet_shell::start::Start;
use velvet_shell::sample::{items, part, status};
use velvet_shell::*;

fn main() -> velvet_gfx::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let which = a.get(3).cloned().unwrap_or_default();
    let opacity = a.get(4).and_then(|v| v.parse().ok()).unwrap_or(50);
    let dir = PathBuf::from(&a[1]);
    std::fs::create_dir_all(&dir).unwrap();
    let g = Gpu::new()?;
    set_gpu(&g);
    desk::DETACHED.store(true, std::sync::atomic::Ordering::Relaxed);
    let wall = Image::load(&g, a[2].as_ref(), 1920)?;
    apps::start();
    control::set_brightness_shown(Some(0.7));
    sys::net::set_sample();
    world::update(world::Topic::Config, |w| *w = velvet_art::Data::sample());
    let note = |number, app: &str, title: &str, body: &str, minutes| Shown { number, app: app.into(), id: String::new(), title: title.into(), body: body.into(), icon: None, minutes };
    Today::sample(vec![
        note(1, "Correo", "Reunión del jueves", "La pasamos a las diez para que llegue todo el mundo. Lleva los bocetos si puedes.", 0),
        note(2, "Calendario", "Comida con el equipo", "Empieza en 15 minutos", 14),
        note(3, "Velvet Desktop", "Fondo descargado", "Ya está en tu biblioteca", 130),
    ]);
    let warm = || {
        items().iter().for_each(|i| drop(apps::icon(&i.icon)));
        apps::all().iter().take(80).for_each(|a| drop(apps::icon(&a.path())));
    };
    window::timer(2500, false, warm);
    window::timer(6500, false, move || {
        let g = gpu();
        let (w, h) = (1536.0, 864.0);
        let mods = |id: &str, theme: &str, accent: &str| Mod { id: id.into(), selected_theme: Some(theme.into()), desk_accent: accent.into(), glass_blur: opacity, ..Default::default() };
        for (name, m, what) in [
            ("glassos-claro", mods(GLASSOS, "GlassOS Claro", ""), "dock"),
            ("glassos-oscuro", mods(GLASSOS, "GlassOS Oscuro", ""), "menu"),
            ("glassos-apps", mods(GLASSOS, "GlassOS Claro", ""), "grid"),
            ("glassos-control", mods(GLASSOS, "GlassOS Claro", ""), "control"),
            ("glassos-control-oscuro", mods(GLASSOS, "GlassOS Oscuro", ""), "control"),
            ("glassos-editar", mods(GLASSOS, "GlassOS Claro", ""), "edit"),
            ("glassos-hoy", mods(GLASSOS, "GlassOS Claro", ""), "today"),
            ("glassos-hoy-oscuro", mods(GLASSOS, "GlassOS Oscuro", ""), "today"),
            ("glassos-ventanas", mods(GLASSOS, "GlassOS Claro", ""), "windows"),
            ("velvet-hoy", mods(DESKTOP, "Aurora", "Rosa"), "today"),
            ("glassos-buscar", mods(GLASSOS, "GlassOS Oscuro", ""), "search"),
            ("velvet-negro", mods(DESKTOP, "Negro", "Del tema"), "menu"),
            ("velvet-aurora", mods(DESKTOP, "Aurora", "Rosa"), "start"),
            ("velvet-blanco", mods(DESKTOP, "Blanco", "Azul"), "dock"),
        ] {
            if !name.contains(&which) {
                continue;
            }
            let style = Style::of(&m);
            let (mut top, mut dock, mut grid) = (Top::new(style), Dock::new(&m), Grid::new(style));
            top.app = "Microsoft Edge".into();
            top.spaces = (3, 1);
            top.status = status();
            dock.items = items();
            dock.trash_full = name.ends_with("claro");
            if what == "menu" {
                top.open = Some(if style.velvet { "logo".into() } else { "Archivo".into() });
            }
            let mut start = Start::new(&Mod { selected_theme: Some(if what == "search" { "Solo búsqueda" } else { "Cristal" }.into()), ..Default::default() });
            if what == "search" {
                start.query.set("co");
                start.search_now();
            }
            let mut menu = Menu::new(entries(top.open.as_deref().unwrap_or("logo"), "Microsoft Edge", 1));
            let mut center = Control::of_desktop(&style, 800.0);
            if what == "edit" {
                center = center.editing();
            }
            let mut parts: Vec<Control> = [0, 1, 4].into_iter().map(|t| Control::section(&style, t)).collect();
            let mut today = Today::new(style, 780.0);
            let tiles = [("Velvet Desktop", 1, rect(90.0, 60.0, 980.0, 640.0)), ("Descargas", 0, rect(700.0, 120.0, 720.0, 520.0)), ("Calculadora", 3, rect(1100.0, 300.0, 330.0, 480.0)), ("Dibujo", 5, rect(300.0, 250.0, 800.0, 500.0)), ("Configuración", 6, rect(200.0, 100.0, 900.0, 600.0))];
            let tiles = tiles.into_iter().enumerate().map(|(i, (t, n, from))| Tile { hwnd: -40 - i as isize, title: t.into(), icon: items()[n].icon.clone(), from }).collect();
            let mut all = Overview::new(style, (3, 0), tiles);
            let t = std::time::Instant::now();
            let img = ui::snapshot(&g, w, h, 1.25, &wall, 40, |ui| {
                ui.scope = 1;
                let th = top.height();
                part(ui, rect(0.0, 0.0, w, th), |ui| top.paint(ui));
                if what == "grid" {
                    ui.scope = 3;
                    grid.paint(ui);
                    return;
                }
                if what == "windows" {
                    ui.scope = 3;
                    ui.mouse = Some((w / 2.0, h / 2.0 + 90.0));
                    all.paint(ui);
                    ui.mouse = None;
                    return;
                }
                ui.scope = 2;
                let dh = dock.height();
                if what == "dock" {
                    ui.mouse = Some((w / 2.0 - 60.0, h - 40.0));
                }
                part(ui, rect(0.0, h - dh, w, dh), |ui| dock.paint(ui));
                ui.mouse = None;
                ui.scope = 4;
                match what {
                    "control" | "edit" => {
                        popup::preview(ui, &mut center, &style.skin(), w - 300.0, 42.0);
                        for (i, c) in parts.iter_mut().enumerate() {
                            ui.scope = 10 + i as u64;
                            popup::preview(ui, c, &style.skin(), 40.0 + i as f32 * 370.0, 60.0);
                        }
                    }
                    "today" => {
                        popup::preview(ui, &mut today, &style.skin(), w - 354.0, 42.0);
                    }
                    "menu" => {
                        let key = top.open.clone().unwrap_or_default();
                        let r = top.places.iter().find(|p| p.0 == key).map(|p| p.1).unwrap_or_default();
                        popup::preview(ui, &mut menu, &style.skin(), r.x + 6.0, r.bottom() + 8.0);
                    }
                    "start" => {
                        popup::preview(ui, &mut start, &style.skin(), 430.0, 60.0);
                    }
                    "search" => {
                        popup::preview(ui, &mut start, &style.skin(), 430.0, 170.0);
                    }
                    _ => {}
                }
            })
            .unwrap();
            println!("{name}: {:.1} ms por cuadro", t.elapsed().as_secs_f32() * 1000.0 / 40.0);
            image::save(&g, &img.tex, &dir.join(format!("{name}.png"))).unwrap();
        }
        window::exit()
    });
    window::run();
    Ok(())
}
