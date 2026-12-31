//! What the start menu and the quick search look through: programs, Windows settings and the person's files.
use crate::apps::{self, App};
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Instant, SystemTime};

#[derive(Clone, Debug)]
pub enum What {
    App(App),
    File(PathBuf),
    Setting(&'static str),
}

#[derive(Clone, Debug)]
pub struct Hit {
    pub what: What,
    pub name: String,
    /// "Aplicación", the folder of a file...
    pub detail: String,
}

impl Hit {
    pub fn app(a: &App) -> Hit {
        Hit { what: What::App(a.clone()), name: a.name.clone(), detail: "Aplicación".into() }
    }
    pub fn file(p: PathBuf) -> Hit {
        let name = p.file_name().unwrap_or_default().to_string_lossy().trim_end_matches(".lnk").to_owned();
        let detail = p.parent().and_then(|d| d.file_name()).unwrap_or_default().to_string_lossy().into_owned();
        Hit { what: What::File(p), name, detail }
    }
    /// For `apps::icon`; settings have a glyph instead.
    pub fn icon(&self) -> String {
        match &self.what {
            What::App(a) => a.path(),
            What::File(p) => p.to_string_lossy().into_owned(),
            What::Setting(_) => String::new(),
        }
    }
    pub fn run(&self) {
        match &self.what {
            What::App(a) => apps::launch(&a.path()),
            What::File(p) => apps::launch(&p.to_string_lossy()),
            What::Setting(u) => apps::launch(u),
        }
    }
}

const SETTINGS: &[(&str, &str)] = &[
    ("Configuración", "ms-settings:"),
    ("Pantalla y resolución", "ms-settings:display"),
    ("Luz nocturna", "ms-settings:nightlight"),
    ("Sonido", "ms-settings:sound"),
    ("Mezclador de volumen", "ms-settings:apps-volume"),
    ("Notificaciones", "ms-settings:notifications"),
    ("Concentración", "ms-settings:quiethours"),
    ("Batería y energía", "ms-settings:powersleep"),
    ("Ahorro de energía", "ms-settings:batterysaver"),
    ("Almacenamiento", "ms-settings:storagesense"),
    ("Multitarea y escritorios", "ms-settings:multitasking"),
    ("Escritorio remoto", "ms-settings:remotedesktop"),
    ("Portapapeles", "ms-settings:clipboard"),
    ("Acerca de este PC", "ms-settings:about"),
    ("Bluetooth y dispositivos", "ms-settings:bluetooth"),
    ("Impresoras y escáneres", "ms-settings:printers"),
    ("Ratón", "ms-settings:mousetouchpad"),
    ("Panel táctil", "ms-settings:devices-touchpad"),
    ("Teclado y escritura", "ms-settings:typing"),
    ("USB", "ms-settings:usb"),
    ("Wi-Fi", "ms-settings:network-wifi"),
    ("Red e Internet", "ms-settings:network-status"),
    ("VPN", "ms-settings:network-vpn"),
    ("Modo avión", "ms-settings:network-airplanemode"),
    ("Zona con cobertura inalámbrica móvil", "ms-settings:network-mobilehotspot"),
    ("Proxy", "ms-settings:network-proxy"),
    ("Colores y modo oscuro", "ms-settings:colors"),
    ("Pantalla de bloqueo", "ms-settings:lockscreen"),
    ("Temas", "ms-settings:themes"),
    ("Fuentes", "ms-settings:fonts"),
    ("Aplicaciones instaladas", "ms-settings:appsfeatures"),
    ("Aplicaciones predeterminadas", "ms-settings:defaultapps"),
    ("Aplicaciones de inicio", "ms-settings:startupapps"),
    ("Cuentas", "ms-settings:yourinfo"),
    ("Opciones de inicio de sesión", "ms-settings:signinoptions"),
    ("Fecha y hora", "ms-settings:dateandtime"),
    ("Idioma y región", "ms-settings:regionlanguage"),
    ("Modo de juego", "ms-settings:gaming-gamemode"),
    ("Accesibilidad", "ms-settings:easeofaccess"),
    ("Tamaño del texto", "ms-settings:easeofaccess-display"),
    ("Privacidad y seguridad", "ms-settings:privacy"),
    ("Permisos de cámara", "ms-settings:privacy-webcam"),
    ("Permisos de micrófono", "ms-settings:privacy-microphone"),
    ("Seguridad de Windows", "windowsdefender:"),
    ("Windows Update", "ms-settings:windowsupdate"),
    ("Recuperación", "ms-settings:recovery"),
    ("Panel de control", "control.exe"),
    ("Administrador de dispositivos", "devmgmt.msc"),
    ("Administración de discos", "diskmgmt.msc"),
];

/// Lower case and without accents.
pub fn plain(s: &str) -> String {
    s.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' | 'ã' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// How well a name answers, 0 = not at all. Both already plain.
pub fn score(name: &str, q: &str) -> u32 {
    if name == q {
        return 100;
    }
    if name.starts_with(q) {
        return 80;
    }
    let words = || name.split([' ', '-', '_', '.', '(']);
    if words().any(|w| w.starts_with(q)) {
        return 60;
    }
    // "vs code", "bl notas": each piece starts a word, in order.
    let mut w = words();
    if q.contains(' ') && q.split(' ').filter(|p| !p.is_empty()).all(|p| w.any(|x| x.starts_with(p))) {
        return 50;
    }
    // Initials: "wt" for Windows Terminal.
    if q.len() > 1 && words().filter_map(|w| w.chars().next()).collect::<String>().starts_with(q) {
        return 45;
    }
    if name.contains(q) { 30 } else { 0 }
}

/// Best first: programs, then settings, then files.
pub fn search(q: &str, max: usize) -> Vec<Hit> {
    let q = plain(q.trim());
    if q.is_empty() {
        return vec![];
    }
    let mut v: Vec<(u32, usize, Hit)> = vec![];
    for a in apps::all().iter() {
        let s = score(&plain(&a.name), &q);
        if s > 0 {
            v.push((s + 10, a.name.len(), Hit::app(a)));
        }
    }
    for (n, u) in SETTINGS {
        let s = score(&plain(n), &q);
        if s > 0 {
            v.push((s, n.len(), Hit { what: What::Setting(u), name: n.to_string(), detail: "Configuración de Windows".into() }));
        }
    }
    if q.len() > 1 {
        let f = FILES.lock().unwrap();
        let mut n = 0;
        for (name, path) in f.1.iter() {
            let s = score(name, &q);
            if s > 0 {
                v.push((s.saturating_sub(12), name.len() + 20, Hit::file(path.clone())));
                n += 1;
                if n > 400 {
                    break;
                }
            }
        }
    }
    v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)).then_with(|| a.2.name.cmp(&b.2.name)));
    v.truncate(max);
    v.into_iter().map(|x| x.2).collect()
}

static FILES: Mutex<(Option<Instant>, Vec<(String, PathBuf)>)> = Mutex::new((None, vec![]));
static READING: AtomicBool = AtomicBool::new(false);

/// Reads the names in the person's folders again, if it was a while ago. Nothing leaves the PC.
pub fn refresh_files() {
    if FILES.lock().unwrap().0.is_some_and(|t| t.elapsed().as_secs() < 300) || READING.swap(true, Ordering::Relaxed) {
        return;
    }
    std::thread::spawn(|| {
        use windows::Win32::UI::Shell::*;
        let mut out = vec![];
        for id in [&FOLDERID_Desktop, &FOLDERID_Documents, &FOLDERID_Downloads, &FOLDERID_Pictures, &FOLDERID_Videos, &FOLDERID_Music] {
            if let Some(p) = crate::sys::folder(id) {
                walk(p, &mut out);
            }
        }
        *FILES.lock().unwrap() = (Some(Instant::now()), out);
        READING.store(false, Ordering::Relaxed);
    });
}

const SKIP: &[&str] = &["node_modules", "target", "build", "dist", "obj", "bin", "venv", "__pycache__", "library", "deriveddatacache", "intermediate"];

/// shortcut: 40 000 names and six levels deep; ask Windows' search index if someone keeps more.
fn walk(dir: PathBuf, out: &mut Vec<(String, PathBuf)>) {
    let mut todo = vec![(dir, 0)];
    while let Some((d, depth)) = todo.pop() {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with(['.', '~', '$']) || name == "desktop.ini" || out.len() > 40_000 {
                continue;
            }
            let is_dir = e.file_type().is_ok_and(|t| t.is_dir());
            // The insides of programming projects are thousands of names nobody looks for here.
            if is_dir && (SKIP.contains(&name.to_lowercase().as_str()) || (depth > 0 && e.path().join(".git").exists())) {
                out.push((plain(&name), e.path()));
                continue;
            }
            out.push((plain(&name), e.path()));
            if is_dir && depth < 6 {
                todo.push((e.path(), depth + 1));
            }
        }
    }
}

/// Last things opened, newest first, with when.
pub fn recent(n: usize) -> Vec<(Hit, String)> {
    let dir = std::env::var("APPDATA").unwrap_or_default() + "\\Microsoft\\Windows\\Recent";
    let mut v: Vec<(SystemTime, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|f| f.path().extension().is_some_and(|e| e == "lnk"))
        .filter_map(|f| Some((f.metadata().ok()?.modified().ok()?, f.path())))
        .collect();
    v.sort_by(|a, b| b.0.cmp(&a.0));
    let mut out: Vec<(Hit, String)> = vec![];
    for (t, p) in v {
        // Addresses and settings pages also leave shortcuts there.
        let name = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        if name.contains("ms-") || name.starts_with("http") || out.iter().any(|o| o.0.name == name) {
            continue;
        }
        out.push((Hit { name, detail: "Reciente".into(), what: What::File(p) }, ago(t.elapsed().unwrap_or_default().as_secs())));
        if out.len() == n {
            break;
        }
    }
    out
}

pub fn ago(s: u64) -> String {
    match s {
        0..60 => "Ahora".into(),
        60..3600 => format!("Hace {} min", s / 60),
        3600..86400 => format!("Hace {} h", s / 3600),
        86400..172800 => "Ayer".into(),
        s => format!("Hace {} días", s / 86400),
    }
}

#[test]
fn the_best_answer_comes_first() {
    let best = |q: &str, names: &[&str]| names.iter().max_by_key(|n| (score(&plain(n), &plain(q)), std::cmp::Reverse(n.len()))).unwrap().to_string();
    assert_eq!(best("bloc", &["Desbloquear", "Bloc de notas", "Mi bloc"]), "Bloc de notas");
    assert_eq!(best("codigo", &["Visual Studio", "Código"]), "Código");
    assert_eq!(best("wt", &["Swtor", "Windows Terminal"]), "Windows Terminal");
    assert_eq!(best("vis co", &["Visor de compras", "Visual Studio Code"]), "Visor de compras");
    assert_eq!(score("paint", "zz"), 0);
}
