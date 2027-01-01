//! film.exe <out.mp4 | folder | -> <from> <to> <frames a second> [width height]   The opening as a film (needs ffmpeg in the
//! path) or as pictures (- only measures), drawn frame by frame with its own clock.
use std::io::Write;
use std::path::Path;
use velvet_app::{App, intro::Intro};
use velvet_gfx::*;
use velvet_shell::{desk, set_gpu};

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let n = |i: usize, d: f32| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (from, to, fps, w, h) = (n(2, 0.0), n(3, 9.0), n(4, 30.0), n(5, 1280.0) as u32, n(6, 800.0) as u32);
    let g = Gpu::new()?;
    set_gpu(&g);
    desk::DETACHED.store(true, std::sync::atomic::Ordering::Relaxed);
    let mut app = App::new();
    app.alone = true;
    app.intro = Some(Intro::new());
    let tex = g.texture(w, h, false)?;
    let mut ui = Ui::new(Canvas::new(&g, h as f32 / 800.0)?);
    let film = a[1].ends_with(".mp4");
    let mut enc = film.then(|| {
        let size = format!("{w}x{h}");
        let fps = fps.to_string();
        let args = ["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "bgra", "-s", &size, "-r", &fps, "-i", "-", "-c:v", "libx264", "-crf", "17", "-pix_fmt", "yuv420p", "-movflags", "+faststart", &a[1]];
        std::process::Command::new("ffmpeg").args(args).stdin(std::process::Stdio::piped()).spawn().expect("ffmpeg")
    });
    if !film && a[1] != "-" {
        std::fs::create_dir_all(&a[1]).unwrap();
    }
    // The pictures keep a steady clock even when few are wanted.
    let sub = if film { 1 } else { (30.0 / fps).ceil().max(1.0) as u32 };
    let (mut cost, mut drawn) = (0.0, 0);
    for i in 0..=(to * fps) as u32 * sub {
        let t = i as f32 / (fps * sub as f32);
        let clock = std::time::Instant::now();
        ui.c.begin(&tex, Color::BLACK)?;
        ui.begin(1.0 / (fps * sub as f32));
        app.draw(&mut ui);
        ui.end();
        ui.c.end()?;
        if a[1] == "-" && t < from {
            image::read(&g, &tex)?;
        }
        if t < from || i % sub != 0 {
            continue;
        }
        if let Some(e) = &mut enc {
            e.stdin.as_mut().unwrap().write_all(&image::read(&g, &tex)?.data).unwrap();
        } else if a[1] == "-" {
            // Reading it back waits for the card.
            image::read(&g, &tex)?;
        } else {
            image::save(&g, &tex, &Path::new(&a[1]).join(format!("{t:05.2}.jpg")))?;
        }
        cost += clock.elapsed().as_secs_f32() * 1000.0;
        drawn += 1;
    }
    if let Some(mut e) = enc {
        drop(e.stdin.take());
        let _ = e.wait();
    }
    println!("{drawn} cuadros, {:.1} ms cada uno con su copia", cost / drawn.max(1) as f32);
    window::exit()
}
