//! cargo run -p velvet-shell --example mac_edit -- out.png wallpaper.jpg   Changes the macOS control centre with an invented pointer.
use velvet_core::mods::{GLASSOS, Mod};
use velvet_gfx::ui::{Button, Event};
use velvet_gfx::{Gpu, Image, image, ui, window};
use velvet_shell::control::{self, Control};
use velvet_shell::desktop::Style;
use velvet_shell::*;

fn main() -> velvet_gfx::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let g = Gpu::new()?;
    set_gpu(&g);
    desk::DETACHED.store(true, std::sync::atomic::Ordering::Relaxed);
    let wall = Image::load(&g, a[2].as_ref(), 1920)?;
    apps::start();
    control::set_brightness_shown(Some(0.7));
    sys::net::set_sample();
    window::timer(3000, false, move || {
        let style = Style::of(&Mod { id: GLASSOS.into(), selected_theme: Some("GlassOS Oscuro".into()), ..Default::default() });
        let mut c = Control::of_desktop(&style, 900.0);
        let (x, y) = (60.0, 30.0);
        let (cell, step) = (67.0, 77.0);
        // Frame, what happens then, and the pieces there have to be afterwards.
        let foot = (x + 149.0, y + 6.0 * step + 13.0);
        let (first, third) = ((x + 50.0, y + 30.0), (x + 60.0, y + 2.0 * step + 30.0));
        let mut script: Vec<(usize, Event)> = vec![];
        let mut at = 20;
        let mut press = |from: (f32, f32), to: (f32, f32)| {
            script.push((at, Event::Move(from.0, from.1)));
            script.push((at + 1, Event::Down(Button::Left)));
            for i in 1..=6 {
                let k = i as f32 / 6.0;
                script.push((at + 1 + i, Event::Move(from.0 + (to.0 - from.0) * k, from.1 + (to.1 - from.1) * k)));
            }
            script.push((at + 14, Event::Up(Button::Left)));
            at += 34;
        };
        press(foot, foot);
        let size = (x + 2.0 * cell + 10.0 - 7.0, y + cell - 7.0);
        press(size, size);
        press(size, size);
        press(first, third);
        let less = (x + 7.0, y + 7.0);
        press(less, less);
        // The first of the shelf: there is one row less now.
        for _ in 0..3 {
            press((x + 50.0, y + 5.0 * step + 26.0 + 10.0 + 80.0), (x + 50.0, y + 5.0 * step + 26.0 + 10.0 + 80.0));
        }
        let mut seen: Vec<String> = vec![];
        let mut n = 0;
        let img = ui::snapshot(&gpu(), 760.0, 900.0, 1.25, &wall, 330, |ui| {
            script.iter().filter(|e| e.0 == n).for_each(|e| ui.event(e.1.clone()));
            popup::preview(ui, &mut c, &style.skin(), x, y);
            if n % 34 == 19 {
                seen.push(c.pieces());
            }
            n += 1;
        })
        .unwrap();
        seen.iter().for_each(|s| println!("{s}"));
        image::save(&gpu(), &img.tex, a[1].as_ref()).unwrap();
        window::exit()
    });
    window::run();
    Ok(())
}
