//! cargo run --example play -- outdir files...   Checks that each video or GIF decodes, with its real frame rate.
use std::time::{Duration, Instant};
use velvet_gfx::*;
fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let gpu = Gpu::new()?;
    std::fs::create_dir_all(&a[1]).unwrap();
    for (n, f) in a[2..].iter().enumerate() {
        let t0 = Instant::now();
        let (mut frames, mut worst, mut last) = (0, 0f32, None::<Instant>);
        let mut tex = None;
        let mut first = 0.0;
        let gif = f.ends_with(".gif");
        let mut g = gif.then(|| video::Gif::open(&gpu, f.as_ref()));
        let mut v = if gif { None } else { Some(video::Video::open(&gpu, f.as_ref(), 1920, true)?) };
        while t0.elapsed() < Duration::from_millis(2500) {
            let (new, wait) = match (&mut v, &mut g) {
                (Some(v), _) => (v.tick(), v.wait()),
                (_, Some(g)) => (g.tick(), g.wait()),
                _ => unreachable!(),
            };
            if new {
                frames += 1;
                match last {
                    Some(l) => worst = worst.max(l.elapsed().as_secs_f32()),
                    None => first = t0.elapsed().as_secs_f32(),
                }
                last = Some(Instant::now());
                tex = v.as_ref().and_then(|v| v.tex.clone()).or_else(|| g.as_ref().and_then(|g| g.tex.clone()));
            }
            if v.as_ref().is_some_and(|v| v.failed()) {
                break;
            }
            std::thread::sleep(Duration::from_secs_f32(wait.min(0.004)));
        }
        let name = std::path::Path::new(f).file_name().unwrap().to_string_lossy().into_owned();
        match tex {
            Some(t) => {
                let (w, h) = Gpu::size(&t);
                println!("{n:2} ok {w}x{h} first {first:.2}s, {:.1} fps, longest gap {:.0} ms  {name}", (frames - 1) as f32 / (2.5 - first), worst * 1000.0);
                image::save(&gpu, &t, &std::path::Path::new(&a[1]).join(format!("{n}.jpg")))?;
            }
            None => println!("{n:2} FAILED {name}"),
        }
    }
    Ok(())
}
