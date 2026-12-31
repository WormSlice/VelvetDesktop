//! cargo run -p velvet-art --example widgets -- out/widgets wall.jpg [id...]   Draws the widgets over a picture, by group.
use velvet_art::{Data, widgets};
use velvet_gfx::*;
fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let dir = std::path::PathBuf::from(&a[1]);
    std::fs::create_dir_all(&dir).unwrap();
    let gpu = Gpu::new()?;
    let wall = Image::load(&gpu, std::path::Path::new(&a[2]), 2400)?;
    let data = Data { time: 37.0, ..Data::sample() };
    let pass = std::rc::Rc::new(GlassPass::new(&gpu)?);
    let mut sheets: Vec<(String, Vec<&widgets::Design>)> = vec![];
    if a.len() > 3 {
        sheets.push(("elegidos".into(), widgets::DESIGNS.iter().filter(|d| a[3..].iter().any(|x| x == d.id)).collect()));
    } else {
        for (i, g) in widgets::GROUPS.iter().enumerate() {
            sheets.push((format!("{}", i + 1), widgets::DESIGNS.iter().filter(|d| d.group == *g).collect()));
        }
    }
    for (name, list) in sheets {
        // Rows as wide as the sheet allows.
        let (w, gap) = (1560.0f32, 34.0f32);
        let mut at = vec![];
        let (mut x, mut y, mut row) = (gap, gap, 0.0f32);
        for d in &list {
            if x + d.size.0 + gap > w {
                x = gap;
                y += row + gap;
                row = 0.0;
            }
            at.push((x, y));
            x += d.size.0 + gap;
            row = row.max(d.size.1);
        }
        let h = y + row + gap;
        let none = |_: &str, _: u32| None;
        let under = Canvas::offscreen(&gpu, w, h, 1.0, Color::BLACK, |c| c.cover(&wall, c.bounds(), 0.0, 1.0))?;
        let under = Backdrop::from_image(&gpu, &pass, &under)?;
        let img = ui::snapshot(&gpu, w, h, 1.0, &wall, 40, |ui| {
            for (d, (x, y)) in list.iter().zip(&at) {
                let p = widgets::sample(d, &data);
                let light = under.brightness(rect(*x, *y, d.size.0, d.size.1));
                ui.c.translate(*x, *y);
                ui.scope = ui::id(d.id);
                widgets::paint(d, ui, &data, &p, light, (120.0, -60.0), &none);
                ui.scope = 0;
                ui.c.pop();
            }
        })?;
        image::save(&gpu, &img.tex, &dir.join(format!("{name}.jpg")))?;
        println!("{name}: {} widgets", list.len());
    }
    Ok(())
}
