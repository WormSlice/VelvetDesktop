//! Invented content for previews: the app window and the pictures for review show the real pieces with it.
use crate::bar::Status;
use crate::tasks::{Item, Win};
use velvet_gfx::{Rect, Ui};

pub fn items() -> Vec<Item> {
    let win = |h: isize, t: &str| Win { hwnd: -h, title: t.into(), minimized: false };
    let app = |name: &str, id: &str, pinned: bool, active: bool, windows: Vec<Win>| Item { key: format!("pin:{id}"), name: name.into(), icon: id.into(), launch: id.into(), pinned, active, windows };
    vec![
        app("Explorador de archivos", r"C:\Windows\explorer.exe", true, false, vec![win(1, "Descargas"), win(2, "Imágenes")]),
        app("Microsoft Edge", r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe", true, true, vec![win(3, "Velvet Desktop")]),
        app("Bloc de notas", r"shell:AppsFolder\Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", true, false, vec![]),
        app("Calculadora", r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App", true, false, vec![win(4, "Calculadora")]),
        app("Fotos", r"shell:AppsFolder\Microsoft.Windows.Photos_8wekyb3d8bbwe!App", true, false, vec![]),
        app("Paint", r"shell:AppsFolder\Microsoft.Paint_8wekyb3d8bbwe!App", false, false, vec![win(5, "Dibujo")]),
        app("Configuración", r"shell:AppsFolder\windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel", false, false, vec![win(6, "Configuración")]),
    ]
}

pub fn status() -> Status {
    Status { online: true, wifi: Some(4), net_name: "Casa".into(), volume: 0.6, muted: false, battery: Some(0.72), charging: false, ..Status::now(false) }
}

/// Paints something that believes it owns a window as a part of this picture.
pub fn part<R>(ui: &mut Ui, at: Rect, f: impl FnOnce(&mut Ui) -> R) -> R {
    let (w, h, o, mouse, s) = (ui.c.w, ui.c.h, ui.c.origin, ui.mouse, ui.c.scale);
    ui.c.translate(at.x, at.y);
    (ui.c.w, ui.c.h) = (at.w, at.h);
    ui.c.origin = (o.0 + at.x * s, o.1 + at.y * s);
    ui.mouse = mouse.map(|(x, y)| (x - at.x, y - at.y));
    let r = f(ui);
    ui.mouse = mouse;
    ui.c.origin = o;
    (ui.c.w, ui.c.h) = (w, h);
    ui.c.pop();
    r
}
