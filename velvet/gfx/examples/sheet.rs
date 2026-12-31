//! cargo run --example sheet -- out.jpg columns width files...   Contact sheet with the file names.
use velvet_gfx::*;
fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let (cols, w): (usize, f32) = (a[2].parse().unwrap(), a[3].parse().unwrap());
    let gpu = Gpu::new()?;
    let h = w * 9.0 / 16.0;
    let files = &a[4..];
    let img = Canvas::offscreen(&gpu, w * cols as f32, h * files.len().div_ceil(cols) as f32, 1.0, Color::BLACK, |c| {
        for (i, f) in files.iter().enumerate() {
            let r = rect((i % cols) as f32 * w, (i / cols) as f32 * h, w, h);
            let Ok(p) = Image::load(&gpu, f.as_ref(), w as u32) else { continue };
            c.cover(&p, r.inset(2.0), 0.0, 1.0);
            let name = std::path::Path::new(f).file_stem().unwrap().to_string_lossy().into_owned();
            c.shadow(rect(r.x + 8.0, r.y + 8.0, 120.0, 18.0), 4.0, 14.0, 0.0, Color::BLACK.a(0.6));
            c.label(&name, r.x + 10.0, r.y + 8.0, &Font::ui(13.0).bold(), Color::WHITE, Align::Left);
        }
    })?;
    image::save(&gpu, &img.tex, a[1].as_ref())
}
