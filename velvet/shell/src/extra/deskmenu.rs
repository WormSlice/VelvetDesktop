//! The right click on an empty place of the desktop, and the icons that hide with a double click.
use super::*;
use crate::popup::Entry;
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::UI::Shell::FOLDERID_Desktop;
use windows_core::w;

static HIDDEN: AtomicBool = AtomicBool::new(false);

thread_local! {
    static AT: Cell<POINT> = const { Cell::new(POINT { x: 0, y: 0 }) };
}

fn icon_list() -> Option<HWND> {
    wins::all().into_iter().find_map(|h| unsafe {
        let v = FindWindowExW(Some(h), None, w!("SHELLDLL_DefView"), None).ok()?;
        FindWindowExW(Some(v), None, w!("SysListView32"), None).ok()
    })
}

/// Whether there is an icon there. Asks Explorer, so never from the hook.
fn on_icon(p: POINT) -> bool {
    crate::fx::icons().iter().any(|r| r.contains(p.x as f32, p.y as f32))
}

pub fn right_click(p: POINT) {
    if on_icon(p) {
        return replay_right();
    }
    post(move || {
        AT.set(p);
        let Some(m) = cfg(mods::DESKMENU) else { return };
        let place = Place { anchor: rect(p.x as f32 + 108.0, p.y as f32, 1.0, 1.0), edge: 1, gap: 2.0 };
        popup::menu(place, Skin::of_panel(&m), entries());
    });
}

pub fn double_click(p: POINT) {
    if !on_icon(p) {
        post(toggle_icons);
    }
}

pub fn toggle_icons() {
    let Some(h) = icon_list() else { return };
    let hide = unsafe { IsWindowVisible(h) }.as_bool();
    HIDDEN.store(hide, Relaxed);
    unsafe {
        let _ = ShowWindowAsync(h, if hide { SW_HIDE } else { SW_SHOWNA });
    }
}

pub fn icons_back() {
    if HIDDEN.swap(false, Relaxed) {
        show_icons();
    }
}

/// Unless the person hid them with Windows' own menu.
pub fn show_icons() {
    const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
    if crate::sys::user::reg_number(HKEY_CURRENT_USER, KEY, "HideIcons") != Some(1) && let Some(h) = icon_list() {
        unsafe {
            let _ = ShowWindowAsync(h, SW_SHOWNA);
        }
    }
}

pub fn entries() -> Vec<Entry> {
    use crate::{open, open_app};
    let paused = crate::rules::is_paused();
    vec![
        Entry::item("\u{E893}", "Otro fondo", crate::next_wallpaper),
        Entry::item(if paused { "\u{E768}" } else { "\u{E769}" }, if paused { "Reanudar el fondo" } else { "Pausar el fondo" }, || {
            crate::rules::toggle();
        }),
        Entry::item("\u{E7B5}", "Elegir fondo", || open_app("walls")),
        Entry::item("\u{E71D}", "Widgets", || open_app("widgets")),
        Entry::item("\u{E790}", "Temas", || open_app("themes")),
        Entry::item("\u{E70F}", "Mods", || open_app("mods")),
        Entry::Line,
        Entry::item("\u{E8B7}", "Abrir la carpeta Escritorio", || {
            if let Some(d) = crate::sys::folder(&FOLDERID_Desktop) {
                open(&d.to_string_lossy());
            }
        }),
        Entry::item("\u{E7B3}", if HIDDEN.load(Relaxed) { "Mostrar los iconos" } else { "Ocultar los iconos" }, toggle_icons),
        Entry::item("\u{E7F4}", "Configuración de pantalla", || open("ms-settings:display")),
        Entry::Line,
        Entry::item("\u{E712}", "Menú de Windows", || {
            // Where it was asked, once ours is gone.
            window::timer(180, false, || {
                let p = AT.get();
                unsafe {
                    let _ = SetCursorPos(p.x, p.y);
                }
                replay_right();
            });
        }),
    ]
}
