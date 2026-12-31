//! Reads the data folder (VELVET_DATA to use a copy) and prints what 2.0 understands of it.
fn main() {
    let s = velvet_core::settings::Settings::load();
    println!("volumen {} pausa {} biblioteca {}", s.volume, s.focus_pause, s.library().display());
    for m in velvet_core::mods::load() {
        println!("{} {} {:?} blur {}", if m.is_enabled { "ON " } else { "off" }, m.id, m.selected_theme, m.glass_blur);
    }
    let i = velvet_core::island::Island::load();
    println!("isla {} {} pods {:?}", i.enabled, i.theme, i.pods.iter().map(|p| p.kind.as_str()).collect::<Vec<_>>());
    let l = velvet_core::library::scan(&s.library());
    println!("fondos {}", l.len());
    for w in l.iter().take(4) {
        println!("  {:?} {} mini:{}", w.kind, w.title, w.thumb.is_some());
    }
    for e in velvet_core::layout::load() {
        println!("{} -> {} ok:{}", e.screen.device_name, e.wallpaper, std::path::Path::new(&e.wallpaper).exists());
    }
}
