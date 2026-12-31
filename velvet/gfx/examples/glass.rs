//! cargo run --example glass -- wallpaper.jpg out.png
use velvet_gfx::*;
use velvet_gfx::glass::GlassPass;
use std::rc::Rc;
fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let gpu = Gpu::new()?;
    let wall = Image::load(&gpu, a[1].as_ref(), 1920)?;
    let pass = Rc::new(GlassPass::new(&gpu)?);
    let back = Rc::new(Backdrop::from_image(&gpu, &pass, &wall)?);
    let img = Canvas::offscreen(&gpu, wall.w, wall.h, 1.0, Color::BLACK, |c| {
        c.image(&wall, c.bounds(), 1.0);
        c.backdrop = Some(back.clone());
        let r = rect(200.0, 160.0, 420.0, 180.0);
        c.shadow(r, 40.0, 40.0, 14.0, Color::BLACK.a(0.35));
        c.glass(r, 40.0, &GlassStyle::CLEAR);
        c.text("Cristal claro", r, &Font::new("Segoe UI Variable Display", 40.0, 600), Color::WHITE, Align::Center, VAlign::Middle);
        let r = rect(680.0, 160.0, 420.0, 180.0);
        c.shadow(r, 40.0, 40.0, 14.0, Color::BLACK.a(0.35));
        c.glass(r, 40.0, &GlassStyle::FROST);
        c.text("Escarchado 🎧", r, &Font::new("Segoe UI Variable Display", 40.0, 600), Color::WHITE, Align::Center, VAlign::Middle);
        let r = rect(1160.0, 160.0, 420.0, 180.0);
        c.shadow(r, 40.0, 40.0, 14.0, Color::BLACK.a(0.35));
        c.glass(r, 40.0, &GlassStyle::LIGHT);
        c.text("Claro", r, &Font::new("Segoe UI Variable Display", 40.0, 600), Color::hex(0x111114), Align::Center, VAlign::Middle);
        c.icon("\u{E713}", rect(200.0, 400.0, 64.0, 64.0), 40.0, Color::WHITE);
        c.arc(360.0, 440.0, 40.0, 0.0, 250.0, 10.0, Color::hex(0xE8634F));
        c.curve(&[(450.0, 460.0), (500.0, 420.0), (560.0, 470.0), (640.0, 400.0)], 4.0, Color::WHITE);
        if let Some((g, w)) = c.outline("VELVET", &Font::new("Bahnschrift", 200.0, 700)) {
            c.translate(960.0 - w / 2.0, 800.0);
            c.stroke_geometry(&g, 2.0, Color::WHITE);
            c.pop();
        }
    })?;
    image::save(&gpu, &img.tex, a[2].as_ref())
}
