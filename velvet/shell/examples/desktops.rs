//! cargo run -p velvet-shell --example desktops -- outdir wallpaper.jpg   GlassOS and Escritorio Velvet as pictures.
use std::path::PathBuf;
use velvet_core::mods::{DESKTOP, GLASSOS, Mod};
use velvet_gfx::{Gpu, Image, image, rect, ui, window};
use velvet_shell::desktop::{Dock, Grid, Style, Top, entries};
use velvet_shell::popup::{self, Menu};
use velvet_shell::start::Start;
use velvet_shell::sample::{items, part, status};
use velvet_shell::*;

fn main() -> velvet_gfx::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let dir = PathBuf::from(&a[1]);
    std::fs::create_dir_all(&dir).unwrap();
    let g = Gpu::new()?;
    set_gpu(&g);
    desk::DETACHED.store(true, std::sync::atomic::Ordering::Relaxed);
    let wall = Image::load(&g, a[2].as_ref(), 1920)?;
    apps::start();
    let warm = || {
        items().iter().for_each(|i| drop(apps::icon(&i.icon)));
        apps::all().iter().take(80).for_each(|a| drop(apps::icon(&a.path())));
    };
    window::timer(2500, false, warm);
    window::timer(6500, false, move || {
        let g = gpu();
        let (w, h) = (1536.0, 864.0);
        let mods = |id: &str, theme: &str, accent: &str| Mod { id: id.into(), selected_theme: Some(theme.into()), desk_accent: accent.into(), ..Default::default() };
        for (name, m, what) in [
            ("glassos-claro", mods(GLASSOS, "GlassOS Claro", ""), "dock"),
            ("glassos-oscuro", mods(GLASSOS, "GlassOS Oscuro", ""), "menu"),
            ("glassos-apps", mods(GLASSOS, "GlassOS Claro", ""), "grid"),
            ("glassos-buscar", mods(GLASSOS, "GlassOS Oscuro", ""), "search"),
            ("velvet-negro", mods(DESKTOP, "Negro", "Del tema"), "menu"),
            ("velvet-aurora", mods(DESKTOP, "Aurora", "Rosa"), "start"),
            ("velvet-blanco", mods(DESKTOP, "Blanco", "Azul"), "dock"),
        ] {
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
            let mut start = Start::new(&Mod { selected_theme: Some(if what == "search" { "Solo búsqueda" } else { "Liquid Glass" }.into()), ..Default::default() });
            if what == "search" {
                start.query.set("co");
                start.search_now();
            }
            let mut menu = Menu::new(entries(top.open.as_deref().unwrap_or("logo"), "Microsoft Edge", 1));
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
                ui.scope = 2;
                let dh = dock.height();
                if what == "dock" {
                    ui.mouse = Some((w / 2.0 - 60.0, h - 40.0));
                }
                part(ui, rect(0.0, h - dh, w, dh), |ui| dock.paint(ui));
                ui.mouse = None;
                ui.scope = 4;
                match what {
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
