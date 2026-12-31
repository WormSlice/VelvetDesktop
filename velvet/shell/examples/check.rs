//! cargo run -p velvet-shell --example check -- outdir   Runs the background program for a few seconds without
//! touching the desktop: prints what it knows and saves what each monitor would show, also in the middle of a change.
use std::sync::atomic::Ordering;
use velvet_gfx::{Gpu, image, window};
use velvet_shell::*;
use world::Topic;

fn main() -> velvet_gfx::Result<()> {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    let to = std::env::args().nth(2);
    std::fs::create_dir_all(&dir).unwrap();
    desk::DETACHED.store(true, Ordering::Relaxed);
    let g = Gpu::new()?;
    set_gpu(&g);
    sys::start();
    let w = walls::Walls::start(&g)?;
    rules::start();
    bar::start();
    for t in [Topic::Pc, Topic::Weather, Topic::Bands] {
        world::need(t, "prueba", true);
    }
    sys::brightness::ask(|b| println!("brillo {b:?}"));
    let shot = move |name: &str| {
        let p = walls::get().unwrap().picture(0).unwrap();
        image::save(&gpu(), &p, &dir.join(name)).unwrap();
    };
    let shot = std::rc::Rc::new(shot);
    let s = shot.clone();
    window::timer(1500, false, move || s("antes.jpg"));
    window::timer(2600, false, || {
        let d = world::data();
        println!("{:?}", d.now);
        println!("música: activa={} suena={} caratula={} {:.0}/{:.0}s", d.music.active, d.music.playing, d.music.cover.is_some(), d.music.position, d.music.length);
        println!("bandas máx {:.2}", d.bands.iter().cloned().fold(0.0, f32::max));
        println!("cpu {:.2} ram {:.2} disco {:.2} red {:.0}/{:.0} batería {:?} vol {:.2} {}", d.pc.cpu, d.pc.ram, d.pc.disk, d.pc.down_kbs, d.pc.up_kbs, d.pc.battery, d.pc.volume, d.pc.muted);
        let n = sys::net::get();
        println!("en línea={} wifi={:?} interruptor wifi={:?} bluetooth={:?}", n.online, n.wifi, n.wifi_on, n.bluetooth_on);
        println!("salidas de sonido {} sesiones {}", sys::audio::outputs().len(), sys::audio::sessions().len());
        println!("ventanas visibles {} pantalla completa {:?}", wins::visible().len(), wins::fullscreen().is_some());
    });
    if let Some(k) = to {
        let l = velvet_core::layout::load();
        println!("antes: {} fondos guardados", l.len());
        let w2 = w.clone();
        window::timer(2700, false, move || {
            let mut l = l.clone();
            for e in &mut l {
                e.wallpaper = k.clone();
            }
            velvet_core::layout::save(&l);
            w2.apply(true);
        });
        for (ms, n) in [(3050, "cambio1.jpg"), (3250, "cambio2.jpg"), (4600, "despues.jpg")] {
            let s = shot.clone();
            window::timer(ms, false, move || s(n));
        }
    }
    window::timer(5200, false, window::quit);
    window::run();
    for (m, k, t) in w.current() {
        println!("{} {}x{} {:.0}% principal={} -> {t} ({})", m.name, m.rect.w, m.rect.h, m.scale * 100.0, m.primary, k.len());
    }
    window::exit()
}
