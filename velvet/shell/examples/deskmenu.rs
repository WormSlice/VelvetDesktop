//! cargo run -p velvet-shell --example deskmenu -- outdir wallpaper.jpg   The menu of the desktop with each part unfolded.
use velvet_gfx::ui::{Button, Event};
use velvet_gfx::{Gpu, Image, image, ui, window};
use velvet_shell::extra::deskmenu;
use velvet_shell::skin::Skin;
use velvet_shell::*;

fn main() -> velvet_gfx::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    std::fs::create_dir_all(&a[1]).unwrap();
    let g = Gpu::new()?;
    set_gpu(&g);
    desk::DETACHED.store(true, std::sync::atomic::Ordering::Relaxed);
    let wall = Image::load(&g, a[2].as_ref(), 1920)?;
    apps::start();
    world::update(world::Topic::Config, |w| *w = velvet_art::Data::sample());
    let shots: [(&str, &[&str]); 5] = [("fondos", &["Elegir fondo"]), ("temas", &["Temas"]), ("widgets", &["Widgets"]), ("completo", &["Menú completo"]), ("nuevo", &["Menú completo", "Nuevo"])];
    window::timer(1500, false, move || {
        // The pictures of files come from a worker, so a first round only asks for them.
        for round in 0..2 {
            let a = a.clone();
            let wall = wall.clone();
            window::timer(1 + round * 4000, false, move || {
                for (name, open) in shots {
                    let mut m = deskmenu::menu(700.0);
                    open.iter().enumerate().for_each(|(i, t)| m.unfold(i, t));
                    let (mut n, mut saw) = (0, String::new());
                    let img = ui::snapshot(&gpu(), 420.0, 760.0, 1.25, &wall, 60, |ui| {
                        // The pictures are taken and thrown to the left.
                        if name == "widgets" {
                            match n {
                                30 => ui.event(Event::Move(300.0, 230.0)),
                                31 => ui.event(Event::Down(Button::Left)),
                                32..40 => ui.event(Event::Move(300.0 - (n - 31) as f32 * 30.0, 230.0)),
                                40 => ui.event(Event::Up(Button::Left)),
                                _ => {}
                            }
                        }
                        let t = std::time::Instant::now();
                        popup::preview(ui, &mut m, &Skin::glass(0.5, None), 40.0, 20.0);
                        if t.elapsed().as_millis() > 40 {
                            saw += &format!(" {}:{}ms", n, t.elapsed().as_millis());
                        }
                        n += 1;
                    })
                    .unwrap();
                    if round == 1 {
                        image::save(&gpu(), &img.tex, std::path::Path::new(&a[1]).join(format!("{name}.png")).as_ref()).unwrap();
                    }
                    println!("{round} {name} cuadros lentos:{saw}");
                }
                if round == 1 {
                    window::exit()
                }
            });
        }
    });
    window::run();
    Ok(())
}
