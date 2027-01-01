//! cargo run -p velvet-shell --example opacity -- outdir wallpaper.jpg   Every glass piece at 0, 25, 50, 75 and 100 %.
use velvet_core::island::{Island, Pod};
use velvet_core::mods::{GLASSOS, Mod};
use velvet_gfx::{Color, Font, Gpu, Image, image, rect, ui, window};
use velvet_shell::control::Control;
use velvet_shell::desktop::{Dock, Style, Top};
use velvet_shell::island::{State, View_};
use velvet_shell::sample::{items, part, status};
use velvet_shell::*;

fn main() -> velvet_gfx::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let dir = std::path::PathBuf::from(&a[1]);
    std::fs::create_dir_all(&dir).unwrap();
    let g = Gpu::new()?;
    set_gpu(&g);
    desk::DETACHED.store(true, std::sync::atomic::Ordering::Relaxed);
    let wall = Image::load(&g, a[2].as_ref(), 1920)?;
    world::update(world::Topic::Music, |d| *d = velvet_art::Data::sample());
    control::set_brightness_shown(Some(0.7));
    sys::net::set_sample();
    items().iter().for_each(|i| drop(apps::icon(&i.icon)));
    window::timer(1500, false, move || {
        let g = gpu();
        let steps = [0, 25, 50, 75, 100];
        let (cw, h) = (400.0, 900.0);
        let mut pods: Vec<(View_, View_)> = steps
            .iter()
            .map(|v| {
                let make = |open: bool| {
                    let pod = |id: &str, side: &str| Pod { id: id.into(), side: side.into(), kind: "music".into(), title: Some("Música".into()), ..Default::default() };
                    let mut x = View_::new(Island { enabled: true, theme: "cristal".into(), glass_opacity: *v, joined: true, pods: vec![pod("a", "left"), pod("b", "right")], ..Default::default() });
                    x.force = Some(State::Mini);
                    if open {
                        x.open_pod("b");
                    }
                    x
                };
                (make(false), make(true))
            })
            .collect();
        for (name, theme, mine) in [("claro", "GlassOS Claro", "Mosaico"), ("oscuro", "GlassOS Oscuro", "Sencillo Oscuro")] {
            let m = |v: i32, id: &str, t: &str| Mod { id: id.into(), selected_theme: Some(t.into()), glass_blur: v, ..Default::default() };
            let img = ui::snapshot(&g, cw * 5.0, h, 1.0, &wall, 30, |u| {
                for (i, v) in steps.into_iter().enumerate() {
                    let x = i as f32 * cw;
                    u.scope = 1 + i as u64 * 10;
                    let os = m(v, GLASSOS, theme);
                    let mut top = Top::new(Style::of(&os));
                    (top.app, top.status) = ("Velvet".into(), status());
                    u.c.layer(None, 1.0);
                    part(u, rect(x, 0.0, cw - 8.0, 30.0), |u| top.paint(u));
                    u.scope += 1;
                    part(u, rect(x, 50.0, cw - 8.0, 60.0), |u| pods[i].0.draw(u));
                    u.scope += 1;
                    part(u, rect(x, 120.0, cw - 8.0, 200.0), |u| pods[i].1.draw(u));
                    u.scope += 1;
                    let mut c = Control::new(&m(v, "", mine), 900.0);
                    popup::preview(u, &mut c, &skin::Skin::glass(0.5, None), x + 4.0, 330.0);
                    u.scope += 1;
                    let mut dock = Dock::new(&os);
                    dock.items = items().into_iter().take(3).collect();
                    let dh = dock.height();
                    part(u, rect(x, h - dh, cw - 8.0, dh), |u| dock.paint(u));
                    u.c.label(&format!("{v} %"), x + 14.0, 36.0, &Font::ui(13.0).bold(), Color::WHITE, velvet_gfx::Align::Left);
                    u.c.unlayer();
                }
            })
            .unwrap();
            image::save(&g, &img.tex, &dir.join(format!("opacidad-{name}.png"))).unwrap();
        }
        window::exit()
    });
    window::run();
    Ok(())
}
