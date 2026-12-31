//! VELVET_DATA=... editor.exe out/widgets wall.jpg   Draws the panel that personalises some widgets.
use velvet_core::widgets::Placed;
use velvet_gfx::*;
use velvet_shell::{popup, skin::Skin, widget_editor::Editor, world};
fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let gpu = Gpu::new()?;
    velvet_shell::set_gpu(&gpu);
    let wall = Image::load(&gpu, std::path::Path::new(&a[2]), 1920)?;
    let set = |id: &str, o: &[(&str, &str)]| Placed { id: id.into(), options: o.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), ..Default::default() };
    let list = [
        set("note.todo", &[("title", "Hoy"), ("items", "Regar las plantas\n+Mandar el correo\nSalir a caminar")]),
        set("date.countdown", &[("title", "el viaje"), ("date", "2027-02-12"), ("accent", "#5ED39A")]),
        set("clock.tower", &[("font", "Condensada")]),
        set("photo.shape", &[]),
    ];
    let mut e: Vec<Editor> = list.into_iter().filter_map(|p| Editor::of(p, world::clock())).collect();
    let img = ui::snapshot(&gpu, 1480.0, 720.0, 1.25, &wall, 30, |ui| {
        for (i, e) in e.iter_mut().enumerate() {
            ui.scope = i as u64 + 1;
            popup::preview(ui, e, &Skin::glass(0.86, None), 30.0 + i as f32 * 360.0, 34.0);
        }
        ui.scope = 0;
    })?;
    image::save(&gpu, &img.tex, &std::path::Path::new(&a[1]).join("editor.jpg"))
}
