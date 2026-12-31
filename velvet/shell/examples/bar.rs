//! cargo run -p velvet-shell --example bar -- outdir wallpaper.jpg   Every taskbar design as pictures, no windows.
use std::path::PathBuf;
use velvet_core::mods::{Mod, TASKBAR_THEMES};
use velvet_gfx::{Gpu, Image, Rect, Ui, image, rect, ui, window};
use velvet_shell::bar::{Bar, Status};
use velvet_shell::popup::{Entry, Menu, Panel};
use velvet_shell::skin::Skin;
use velvet_shell::tasks::{Item, Win};
use velvet_shell::*;

fn items() -> Vec<Item> {
    let win = |h: isize, t: &str| Win { hwnd: -h, title: t.into(), minimized: false };
    let app = |name: &str, id: &str, pinned: bool, active: bool, windows: Vec<Win>| Item { key: format!("pin:{id}"), name: name.into(), icon: id.into(), launch: id.into(), pinned, active, windows };
    vec![
        app("Explorador de archivos", r"C:\Windows\explorer.exe", true, false, vec![win(1, "Descargas"), win(2, "Imágenes")]),
        app("Microsoft Edge", r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe", true, true, vec![win(3, "Velvet Desktop")]),
        app("Bloc de notas", r"shell:AppsFolder\Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", true, false, vec![]),
        app("Calculadora", r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App", true, false, vec![win(4, "Calculadora")]),
        app("Fotos", r"shell:AppsFolder\Microsoft.Windows.Photos_8wekyb3d8bbwe!App", true, false, vec![]),
        app("Paint", r"shell:AppsFolder\Microsoft.Paint_8wekyb3d8bbwe!App", false, false, vec![win(5, "Dibujo")]),
        app("Configuración", r"shell:AppsFolder\windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel", false, false, vec![win(6, "Configuración")]),
    ]
}

fn status() -> Status {
    Status { online: true, wifi: Some(4), net_name: "Casa".into(), volume: 0.6, muted: false, battery: Some(0.72), charging: false, time: "18:04".into(), date: "jue 31 dic".into() }
}

fn draw(ui: &mut Ui, bar: &mut Bar, at: Rect) {
    // The bar believes it owns a window: a part of this picture.
    let (w, h, o) = (ui.c.w, ui.c.h, ui.c.origin);
    ui.c.translate(at.x, at.y);
    (ui.c.w, ui.c.h) = (at.w, at.h);
    let s = ui.c.scale;
    ui.c.origin = (o.0 + at.x * s, o.1 + at.y * s);
    let mouse = ui.mouse;
    ui.mouse = mouse.map(|(x, y)| (x - at.x, y - at.y));
    bar.items = items();
    bar.status = status();
    bar.paint(ui);
    ui.mouse = mouse;
    ui.c.origin = o;
    (ui.c.w, ui.c.h) = (w, h);
    ui.c.pop();
}

fn main() -> velvet_gfx::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let dir = PathBuf::from(&a[1]);
    std::fs::create_dir_all(&dir).unwrap();
    let g = Gpu::new()?;
    set_gpu(&g);
    let wall = Image::load(&g, a[2].as_ref(), 1920)?;
    for i in items() {
        apps::icon(&i.icon);
    }
    // Icons come from workers.
    window::timer(2500, false, move || {
        let g = gpu();
        let shot = |name: &str, w: f32, h: f32, f: &mut dyn FnMut(&mut Ui)| {
            let t = std::time::Instant::now();
            let img = ui::snapshot(&g, w, h, 1.25, &wall, 24, |u| f(u)).unwrap();
            println!("{name}: {:.1} ms por cuadro", t.elapsed().as_secs_f32() * 1000.0 / 24.0);
            image::save(&g, &img.tex, &dir.join(format!("{name}.png"))).unwrap();
        };
        let cfg = |theme: &str, f: &dyn Fn(&mut Mod)| {
            let mut m = Mod { selected_theme: Some(theme.into()), bar_accent: "#4F8DFF".into(), ..Default::default() };
            f(&mut m);
            if !m.bar_color.is_empty() {
                m.bar_accent.clear();
            }
            m
        };
        let more: Vec<(&str, Mod)> = vec![
            ("Lisa, coral", cfg("Lisa", &|m| m.bar_color = "#E8634F".into())),
            ("Lisa, clara, al inicio y con nombres", cfg("Lisa", &|m| { m.bar_color = "#F2F2F4".into(); m.taskbar_align = "start".into(); m.show_labels = true })),
            ("Isla, azul", cfg("Isla", &|m| m.bar_color = "#2447A8".into())),
            ("Relieve, claro", cfg("Relieve", &|m| m.bar_color = "#E4E5EA".into())),
            ("Tres islas, blanca", cfg("Tres islas", &|m| m.bar_color = "#FFFFFF".into())),
            ("Cápsulas, verde", cfg("Cápsulas", &|m| { m.bar_color = "#1F8A66".into(); m.bar_radius = 30 })),
        ];
        let plain: Vec<(&str, Mod)> = TASKBAR_THEMES.iter().map(|t| (*t, cfg(t, &|_| ()))).collect();
        for (file, set) in [("barras", plain), ("colores", more)] {
            let mut bars: Vec<(&str, Bar)> = set.into_iter().map(|(n, m)| (n, Bar::new(m, 3))).collect();
            shot(file, 1536.0, bars.len() as f32 * 108.0, &mut |ui| {
                for (i, (n, bar)) in bars.iter_mut().enumerate() {
                    let h = bar.thickness();
                    let y = (i + 1) as f32 * 108.0;
                    ui.scope = i as u64 + 1;
                    draw(ui, bar, rect(0.0, y - h, 1536.0, h));
                    ui.c.label(n, 14.0, y - 104.0, &velvet_gfx::Font::ui(13.0).bold(), velvet_gfx::Color::WHITE, velvet_gfx::Align::Left);
                    ui.c.fill(rect(0.0, y - 1.0, 1536.0, 1.0), 0.0, velvet_gfx::Color::BLACK);
                }
            });
        }
        let mut sides: Vec<(Bar, u32)> = [("Isla", 0), ("Lisa", 2)].iter().map(|(t, e)| (Bar::new(cfg(t, &|_| ()), *e), *e)).collect();
        shot("lados", 1000.0, 700.0, &mut |ui| {
            for (bar, e) in &mut sides {
                ui.scope = *e as u64 + 1;
                let t = bar.thickness();
                draw(ui, bar, if *e == 0 { rect(0.0, 0.0, t, 700.0) } else { rect(1000.0 - t, 0.0, t, 700.0) });
            }
        });
        let skins = [Skin::glass(0.5, None), Skin::Solid(Skin::GRAPHITE), Skin::Solid(velvet_gfx::Color::hex(0xF2F2F4))];
        let two = Item { ..items()[0].clone() };
        shot("paneles", 1536.0, 700.0, &mut |ui| {
            for (i, s) in skins.iter().enumerate() {
                let x = 40.0 + i as f32 * 500.0;
                let mut m = Menu::new(vec![
                    Entry::Title("Explorador de archivos".into(), apps::icon(&two.icon)),
                    Entry::Line,
                    Entry::item("\u{E8A7}", "Abrir otra ventana", || ()),
                    Entry::item("\u{E77A}", "Quitar de la barra", || ()),
                    Entry::Line,
                    Entry::check("Siempre visible", true, || ()),
                    Entry::item("\u{E8BB}", "Cerrar todas las ventanas", || ()),
                ]);
                popup::preview(ui, &mut m, s, x, 60.0);
                let mut p = preview::Previews::new(two.clone());
                popup::preview(ui, &mut p, s, x, 330.0);
                let mut l = popup::Label("Casa\nVolumen 60 %\nBatería 72 %".into());
                let (_, _) = l.size(ui);
                popup::preview(ui, &mut l, s, x, 560.0);
            }
        });
        window::exit()
    });
    window::run();
    Ok(())
}
