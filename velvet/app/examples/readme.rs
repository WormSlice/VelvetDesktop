//! VELVET_DATA=... readme.exe out.jpg wallpaper.jpg [set]   One of the sets as a whole desktop, for the README.
use velvet_app::{App, preview};
use velvet_core::mods::LOOKS;
use velvet_gfx::*;
use velvet_shell::world::{self, Topic};
use velvet_shell::{apps, desk, set_gpu};

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let g = Gpu::new()?;
    set_gpu(&g);
    desk::DETACHED.store(true, std::sync::atomic::Ordering::Relaxed);
    apps::start();
    world::on(Topic::Windows, preview::icons_arrived);
    let _app = App::new();
    let wall = Image::load(&g, a[2].as_ref(), 1920)?;
    let look = LOOKS.iter().find(|l| l.id == a.get(3).map_or("atardecer", |s| s)).expect("no hay tal conjunto");
    let draw = move |shots: &mut preview::Shots| {
        let mut ui = Ui::new(Canvas::new(&velvet_shell::gpu(), 1.25).unwrap());
        shots.frame();
        shots.get(&mut ui, "readme", &preview::What::Look(look), Some((&wall, &a[2])), (1536.0, 864.0), 1.0).map(|i| image::save(&velvet_shell::gpu(), &i.tex, a[1].as_ref()).unwrap())
    };
    // The first one asks for the icons; the last has them.
    let state = std::cell::RefCell::new((0, preview::Shots::default()));
    window::timer(2500, true, move || {
        let (n, shots) = &mut *state.borrow_mut();
        preview::icons_arrived();
        draw(shots);
        *n += 1;
        if *n == 3 {
            window::exit();
        }
    });
    window::run();
    Ok(())
}
