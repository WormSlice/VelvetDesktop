//! cargo run -p velvet-art --example preview -- out/scenes [id...]   Renders the wallpapers and times the GPU.
use velvet_art::{Data, scenes};
use velvet_gfx::*;
fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let dir = std::path::PathBuf::from(&a[1]);
    std::fs::create_dir_all(&dir).unwrap();
    let gpu = Gpu::new()?;
    let data = Data { time: 37.0, ..Data::sample() };
    for s in scenes::SCENES.iter().filter(|s| a.len() < 3 || a[2..].iter().any(|x| x == s.id)) {
        let p = match scenes::Player::new(&gpu, s) {
            Ok(p) => p,
            Err(e) => {
                println!("{}: {}", s.id, e.message());
                continue;
            }
        };
        let img = p.still(1920, 1080, &data)?;
        image::save(&gpu, &img.tex, &dir.join(format!("{}.jpg", s.id)))?;
        // Reading back waits for the GPU, so the difference between many frames and one is real drawing time.
        let t0 = std::time::Instant::now();
        for i in 0..20 {
            p.draw(&img.tex, &Data { time: 37.0 + i as f64 / 30.0, ..data.clone() }, (0.5, 0.5))?;
        }
        image::read(&gpu, &img.tex)?;
        println!("{:10} {:4.0}x{:<4.0} {:.1} ms/frame", s.id, img.w, img.h, t0.elapsed().as_secs_f32() * 1000.0 / 20.0);
    }
    Ok(())
}
