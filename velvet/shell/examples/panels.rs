//! cargo run -p velvet-shell --example panels -- outdir wallpaper.jpg [which]   Start menu, control centre and small mods as pictures.
use std::path::PathBuf;
use velvet_core::mods::{CONTROL_THEMES, Mod, START_THEMES};
use velvet_gfx::{Color, Font, Gpu, Image, Ui, image, ui, window};
use velvet_shell::control::{self, Control};
use velvet_shell::find::Hit;
use velvet_shell::skin::Skin;
use velvet_shell::start::Start;
use velvet_shell::*;

fn main() -> velvet_gfx::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let dir = PathBuf::from(&a[1]);
    let a_photo = std::path::absolute(&a[2]).unwrap().to_string_lossy().into_owned();
    let which = a.get(3).cloned().unwrap_or_default();
    std::fs::create_dir_all(&dir).unwrap();
    let g = Gpu::new()?;
    set_gpu(&g);
    desk::DETACHED.store(true, std::sync::atomic::Ordering::Relaxed);
    let wall = Image::load(&g, a[2].as_ref(), 1920)?;
    apps::start();
    world::update(world::Topic::Music, |d| {
        let mut s = velvet_art::Data::sample();
        s.music.cover = Some(wall.clone());
        *d = s;
    });
    control::set_brightness_shown(Some(0.7));
    sys::net::set_sample();
    let warm = |f: &dyn Fn()| f();
    warm(&|| {
        for p in start::pins() {
            if let Some(a) = apps::all().iter().find(|a| a.id.eq_ignore_ascii_case(&p)) {
                apps::icon(&a.path());
            }
        }
    });
    let first = a_photo.clone();
    window::timer(3500, false, move || {
        apps::thumbnail(&first, 640);
        for a in apps::all().iter().take(400) {
            apps::icon(&a.path());
        }
        for p in start::pins() {
            if let Some(a) = apps::all().iter().find(|a| a.id.eq_ignore_ascii_case(&p)) {
                apps::icon(&a.path());
            }
        }
    });
    window::timer(6500, false, move || {
        let g = gpu();
        let shot = |name: &str, w: f32, h: f32, f: &mut dyn FnMut(&mut Ui)| {
            if !name.contains(&which) {
                return;
            }
            let t = std::time::Instant::now();
            let img = ui::snapshot(&g, w, h, 1.0, &wall, 30, |u| f(u)).unwrap();
            println!("{name}: {:.1} ms por cuadro", t.elapsed().as_secs_f32() * 1000.0 / 30.0);
            image::save(&g, &img.tex, &dir.join(format!("{name}.png"))).unwrap();
        };
        let title = |ui: &Ui, t: &str, x: f32, y: f32| ui.c.label(t, x, y, &Font::ui(14.0).bold(), Color::WHITE, velvet_gfx::Align::Left);
        let recent = || {
            ["Presupuesto 2027.xlsx", "Portada.png", "Notas del viaje.docx", "Contrato.pdf"]
                .iter()
                .zip(["Ahora", "Hace 12 min", "Hace 3 h", "Ayer"])
                .map(|(n, w)| (Hit::file(PathBuf::from(r"C:\Windows").join(n)), w.to_string()))
                .collect::<Vec<_>>()
        };
        let mk = |theme: &str, color: &str| {
            let mut m = Mod { id: velvet_core::mods::START.into(), ..Default::default() };
            m.dress(theme);
            m.bar_color = color.into();
            let mut s = Start::new(&m);
            s.recent = recent();
            (s, start::skin_of(&m))
        };
        let mut v: Vec<_> = START_THEMES.iter().map(|t| (*t, mk(t, ""))).collect();
        for (n, part) in v.chunks_mut(5).enumerate() {
            shot(&format!("inicio-{n}"), 2100.0, 1400.0, &mut |ui| {
                let (mut x, mut y, mut tall) = (20.0, 40.0, 0.0f32);
                for (i, (name, (s, k))) in part.iter_mut().enumerate() {
                    ui.scope = i as u64 + 1;
                    let (w, h) = popup::Panel::size(s, ui);
                    if x + w > 2090.0 {
                        (x, y, tall) = (20.0, y + tall + 50.0, 0.0);
                    }
                    title(ui, name, x, y - 24.0);
                    popup::preview(ui, s, k, x, y);
                    (x, tall) = (x + w + 30.0, tall.max(h));
                }
            });
        }
        let mut w = vec![mk("Mosaico", ""), mk("Liquid Glass", "#F4F4F6"), mk("Solo búsqueda", "#18181C"), mk("Liquid Glass", "")];
        w[2].0.query.text = "con".into();
        w[2].0.query.caret = 3;
        w[2].0.query.anchor = 3;
        w[2].0.search_now();
        w[3].0.show_all();
        shot("inicio2", 1500.0, 1360.0, &mut |ui| {
            for (i, (s, k)) in w.iter_mut().enumerate() {
                let (x, y) = [(20.0, 20.0), (830.0, 20.0), (20.0, 640.0), (830.0, 690.0)][i];
                ui.scope = i as u64 + 1;
                popup::preview(ui, s, k, x, y);
            }
        });
        let mut c: Vec<_> = CONTROL_THEMES.iter().map(|t| (*t, Control::new(&Mod { selected_theme: Some(t.to_string()), glass_blur: 45, ..Default::default() }, 960.0))).collect();
        // Those of other systems: as they come, and with the colour and the opacity changed.
        let styles: Vec<&str> = CONTROL_THEMES.iter().copied().filter(|t| t.starts_with("Estilo")).collect();
        for (name, color, v) in [("estilos", "", 85), ("estilos-otros", "alt", 50), ("estilos-claros", "", 0)] {
            let mut e: Vec<_> = styles
                .iter()
                .map(|t| {
                    let other = if color.is_empty() { "" } else if matches!(*t, "Estilo macOS" | "Estilo Galaxy") { "#1C1D22" } else { "#F3F4F7" };
                    Control::new(&Mod { selected_theme: Some(t.to_string()), bar_color: other.into(), glass_blur: v, ..Default::default() }, 960.0)
                })
                .collect();
            shot(name, 1560.0, 1320.0, &mut |ui| {
                for (i, c) in e.iter_mut().enumerate() {
                    let (x, y) = [(20.0, 40.0), (400.0, 40.0), (830.0, 40.0), (20.0, 640.0), (460.0, 640.0), (900.0, 700.0)][i];
                    ui.scope = i as u64 + 1;
                    title(ui, styles[i], x, y - 24.0);
                    popup::preview(ui, c, &Skin::glass(0.5, None), x, y);
                }
            });
        }
        c.retain(|c| !c.0.starts_with("Estilo"));
        let order = ["Liquid Glass", "Liquid Glass Burbujas", "Mosaico", "Velvet", "Grafito", "Sencillo Oscuro", "Sencillo Claro", "Lista Compacta", "Panel Lateral"];
        c.sort_by_key(|c| order.iter().position(|o| *o == c.0));
        shot("control", 2060.0, 1160.0, &mut |ui| {
            for (i, (n, c)) in c.iter_mut().enumerate() {
                let (x, y) = [(30.0, 40.0), (420.0, 40.0), (810.0, 40.0), (30.0, 580.0), (460.0, 580.0), (860.0, 580.0), (1240.0, 580.0), (1240.0, 40.0), (1660.0, 40.0)][i];
                let (x, y) = if *n == "Lista Compacta" { (1240.0, 40.0) } else if *n == "Sencillo Claro" { (860.0, 580.0) } else { (x, y) };
                ui.scope = i as u64 + 1;
                title(ui, n, x, y - 24.0);
                popup::preview(ui, c, &Skin::glass(0.5, None), x, y);
            }
        });
        // Every state, joined and loose, and some of the colours.
        use velvet_core::island::{Island, Pod, PodApp};
        use velvet_shell::island::{Osd, State, Toast, View_};
        let some: Vec<PodApp> = apps::all().iter().filter(|a| ["Bloc de notas", "Calculadora", "Fotos", "Paint", "Reloj", "Cámara", "Configuración"].contains(&a.name.as_str())).map(|a| PodApp { id: a.id.clone(), name: Some(a.name.clone()), icon: None }).collect();
        let photo = a_photo.clone();
        let isle = |theme: &str, joined: bool, pods: bool| {
            let pod = |id: &str, side: &str, kind: &str| Pod { id: id.into(), side: side.into(), kind: kind.into(), ..Default::default() };
            let mut v = View_::new(Island {
                enabled: true,
                joined,
                theme: theme.into(),
                color: "#E0533D".into(),
                pods: if pods { vec![Pod { photo: Some(photo.clone()), ..pod("f", "left", "photo") }, Pod { title: Some("Mi música".into()), ..pod("m", "left", "music") }, Pod { title: Some("Diarias".into()), apps: some.clone(), ..pod("a", "right", "apps") }] } else { vec![] },
                ..Default::default()
            });
            v.set_songs("m", ["Luz de invierno", "Carretera al sur", "Medianoche", "Cinco minutos más", "Olas"].iter().map(|n| PathBuf::from(format!(r"C:\Musica\{n}.mp3"))).collect());
            v
        };
        let mut l: Vec<(View_, State, &str)> = vec![
            (isle("negro", true, true), State::Mini, ""),
            (isle("negro", true, true), State::Player, "m"),
            (isle("negro", true, true), State::Mini, "a"),
            (isle("negro", false, true), State::Home, "f"),
            (isle("negro", false, false), State::Notify, ""),
            (isle("aurora", true, true), State::Osd, ""),
            (isle("blanco", false, true), State::Player, "a"),
            (isle("cristal", true, true), State::Player, "a"),
            (isle("cristal", false, true), State::Mini, ""),
            (isle("cancion", true, true), State::Player, ""),
        ];
        for (v, s, p) in l.iter_mut() {
            v.force = Some(*s);
            v.osd(Osd::Volume(0.62, false));
            v.toast(Toast { app: "Correo".into(), id: String::new(), title: "Laura Méndez".into(), body: "Te mandé las fotos del sábado, mira la tercera".into(), icon: None });
            if !p.is_empty() {
                v.open_pod(p);
            }
        }
        for (i, name) in ["isla1", "isla2"].into_iter().enumerate() {
            let part = &mut l[i * 5..i * 5 + 5];
            shot(name, 1100.0, 1330.0, &mut |ui| {
                let mut y = 0.0;
                for (i, (v, ..)) in part.iter_mut().enumerate() {
                    ui.scope = i as u64 + 1;
                    ui.c.translate(0.0, y);
                    v.draw(ui);
                    ui.c.pop();
                    y += [70.0, 330.0, 300.0, 380.0, 200.0][i];
                    ui.shapes.clear();
                }
            });
        }
        shot("guia", 1160.0, 540.0, &mut |ui| {
            popup::preview(ui, &mut small::Guide, &Skin::glass(0.85, None), 40.0, 40.0);
            popup::preview(ui, &mut small::Note("\u{E718}", "Siempre visible".into()), &Skin::glass(0.8, None), 500.0, 470.0);
        });
        if "fx".contains(&which) || which.starts_with("fx") {
            use velvet_shell::fx::{Effect, Layer, Player, What};
            let clean = ui::snapshot(&g, 1920.0, 1080.0, 1.0, &wall, 1, |_| ()).unwrap();
            let mut boxes = vec![];
            let full = ui::snapshot(&g, 1920.0, 1080.0, 1.0, &wall, 30, |ui| {
                boxes.clear();
                for (i, (n, c)) in c.iter_mut().enumerate().take(4) {
                    let _ = n;
                    ui.scope = i as u64 + 1;
                    let (x, y) = (260.0 + i as f32 * 390.0, 120.0 + (i % 2) as f32 * 260.0);
                    popup::preview(ui, c, &Skin::glass(0.9, None), x, y);
                    boxes.push((What::Window, velvet_gfx::rect(x, y, 350.0, 440.0)));
                }
                ui.scope = 40;
                for (i, a) in apps::all().iter().take(14).enumerate() {
                    let r = velvet_gfx::rect(20.0 + (i / 7) as f32 * 90.0, 30.0 + (i % 7) as f32 * 100.0, 60.0, 60.0);
                    if let Some(p) = apps::icon(&a.path()) {
                        ui.c.image(&p, r, 1.0);
                    }
                    boxes.push((What::Icon, r));
                }
            })
            .unwrap();
            let shot_px = image::read(&g, &full.tex).unwrap();
            for (e, name, times) in [
                (Effect::Sword, "fx-espada", [0.3, 0.55, 1.2, 1.9, 2.2, 2.7, 3.2, 3.9, 4.6]),
                (Effect::Hole, "fx-agujero", [0.4, 1.3, 2.4, 3.6, 4.4, 5.3, 6.2, 7.6, 8.1]),
                (Effect::Dust, "fx-cenizas", [0.5, 1.0, 1.5, 2.0, 2.6, 3.4, 4.6, 5.0, 5.6]),
            ] {
                if !name.starts_with(&which) {
                    continue;
                }
                let layers = boxes.iter().map(|(w, r)| Layer { what: *w, r: *r, pic: None }).collect();
                let p = Player::new(&g, e, &shot_px, Some(&clean.tex), layers).unwrap();
                println!("{name}: {:.1} s", p.length());
                let cell = std::cell::Cell::new(0);
                let mut frames = vec![];
                for t in times {
                    p.draw(t).unwrap();
                    let px = image::read(&g, &p.out.tex).unwrap();
                    frames.push(Image::from_pixels(&g, &px).unwrap());
                    cell.set(cell.get() + 1);
                }
                let t = std::time::Instant::now();
                for i in 0..60 {
                    p.draw(p.length() * i as f32 / 60.0).unwrap();
                }
                let _ = image::read(&g, &p.out.tex);
                println!("{:.1} ms por cuadro", t.elapsed().as_secs_f32() * 1000.0 / 60.0);
                let sheet = ui::snapshot(&g, 1920.0, 1080.0, 1.0, &wall, 1, |ui| {
                    for (i, f) in frames.iter().enumerate() {
                        ui.c.image(f, velvet_gfx::rect((i % 3) as f32 * 640.0, (i / 3) as f32 * 360.0, 638.0, 358.0), 1.0);
                    }
                })
                .unwrap();
                image::save(&g, &sheet.tex, &dir.join(format!("{name}.png"))).unwrap();
            }
        }
        window::exit()
    });
    window::run();
    Ok(())
}
