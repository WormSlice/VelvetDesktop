//! cargo run --example glass -- wallpaper.jpg out.png
use std::rc::Rc;
use velvet_gfx::*;
fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let gpu = Gpu::new()?;
    let wall = Image::load(&gpu, a[1].as_ref(), 1920)?;
    let pass = Rc::new(GlassPass::new(&gpu)?);
    let back = Rc::new(Backdrop::from_image(&gpu, &pass, &wall)?);
    let img = Canvas::offscreen(&gpu, wall.w, wall.h, 1.0, Color::BLACK, |c| {
        c.image(&wall, c.bounds(), 1.0);
        c.backdrop = Some(back.clone());
        let big = Font::new("Segoe UI Variable Display", 34.0, 600);
        let g = GlassStyle::REGULAR;
        for (i, (name, st)) in [
            ("Normal", g.sized(180.0)),
            ("Claro", GlassStyle::CLEAR),
            ("Barra", GlassStyle::BAR),
            ("Coral", g.tint(Color::hex(0xE8634F).a(0.8))),
        ]
        .iter()
        .enumerate()
        {
            for (j, k) in [0.0, 0.5, 1.0].iter().enumerate() {
                let r = rect(80.0 + i as f32 * 450.0, 70.0 + j as f32 * 230.0, 400.0, 170.0);
                let ink = c.glass(r, 44.0, &st.solid(*k));
                c.text(&format!("{name} {k}"), r, &big, ink, Align::Center, VAlign::Middle);
            }
        }
        let y = 820.0;
        let shapes = [(rect(200.0, y, 500.0, 64.0), 32.0), (rect(712.0, y, 64.0, 64.0), 32.0), (rect(800.0, y - 10.0, 160.0, 84.0), 42.0)];
        c.glass_group(&shapes, &GlassStyle::CLEAR.merge(40.0));
        c.glass(rect(1100.0, y, 700.0, 72.0), 36.0, &GlassStyle::BAR);
        if let Some((g, _)) = c.outline("VELVET", &Font::new("Bahnschrift", 110.0, 700)) {
            c.translate(1230.0, 1030.0);
            c.stroke_geometry(&g, 2.0, Color::WHITE);
            c.pop();
        }
    })?;
    image::save(&gpu, &img.tex, a[2].as_ref())
}
