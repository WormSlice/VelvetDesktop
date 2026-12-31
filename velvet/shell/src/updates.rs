//! New versions: the releases published on the project's GitHub page. The installer is only opened when its size and its
//! SHA-256 are the ones GitHub gives for it.
use crate::sys::http;
use serde_json::Value;
use std::path::PathBuf;
use velvet_core::{REPO, VERSION};
use windows::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Update {
    pub version: String,
    pub notes: String,
    pub page: String,
    name: String,
    url: String,
    pub size: u64,
    sha: String,
}

fn numbers(v: &str) -> Vec<u32> {
    v.trim_start_matches(['v', 'V']).split(['.', '-']).map_while(|n| n.parse().ok()).chain([0; 4]).take(4).collect()
}

pub fn newer(a: &str, than: &str) -> bool {
    numbers(a) > numbers(than)
}

/// The release that would be installed, whatever its version.
fn read(r: &Value) -> Option<Update> {
    let text = |v: &Value, k: &str| v[k].as_str().unwrap_or("").to_owned();
    let home = format!("https://github.com/{REPO}/releases/download/");
    let a = r["assets"].as_array()?.iter().find(|a| {
        let n = text(a, "name");
        n.starts_with("VelvetDesktop_Setup_") && n.ends_with("_x64.exe") && !n.contains(['/', '\\']) && text(a, "browser_download_url").starts_with(&home)
    })?;
    Some(Update {
        version: text(r, "tag_name").trim_start_matches('v').into(),
        notes: text(r, "body"),
        page: text(r, "html_url"),
        name: text(a, "name"),
        url: text(a, "browser_download_url"),
        size: a["size"].as_u64()?,
        sha: text(a, "digest").strip_prefix("sha256:")?.to_lowercase(),
    })
}

/// Asks GitHub. `Ok(None)` = this is the last one.
pub fn check(beta: bool) -> Result<Option<Update>, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases{}", if beta { "?per_page=10" } else { "/latest" });
    let v: Value = http::get(&url).map_err(|e| e.message()).and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string()))?;
    let all: Vec<&Value> = v.as_array().map_or(vec![&v], |a| a.iter().collect());
    Ok(all.into_iter().filter(|r| r["draft"] != true).filter_map(read).filter(|u| newer(&u.version, VERSION)).max_by_key(|u| numbers(&u.version)))
}

fn sha256(data: &[u8]) -> String {
    let mut out = [0u8; 32];
    let _ = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, data, &mut out) };
    out.iter().map(|b| format!("{b:02x}")).collect()
}

/// Brings the installer. `tell` hears how much is done, 0..1, and answers whether to go on.
pub fn download(u: &Update, mut tell: impl FnMut(f32) -> bool) -> Result<PathBuf, String> {
    let mut all = Vec::with_capacity(u.size as usize);
    http::fetch(&u.url, |p, _| {
        all.extend_from_slice(p);
        all.len() as u64 <= u.size && tell(all.len() as f32 / u.size.max(1) as f32)
    })
    .map_err(|e| e.message())?;
    if all.len() as u64 != u.size || sha256(&all) != u.sha {
        return Err("La descarga llegó dañada. Vuelve a intentarlo.".into());
    }
    let dir = std::env::temp_dir().join("VelvetDesktop");
    let file = dir.join(&u.name);
    std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&file, &all)).map_err(|e| e.to_string())?;
    Ok(file)
}

/// Opens the installer, which closes Velvet, updates it and opens it again.
pub fn install(file: &std::path::Path) -> Result<(), String> {
    std::process::Command::new(file).args(["/SILENT", "/NOCANCEL"]).spawn().map(drop).map_err(|e| e.to_string())
}

/// Looks a minute after starting and then once a day; a new version is said once.
pub fn watch() {
    use velvet_gfx::window::{post, timer};
    thread_local! {
        static TOLD: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    }
    if crate::desk::DETACHED.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    let look = || {
        crate::sys::spawn(|| {
            let found = check(velvet_core::settings::Settings::load().beta);
            if let Ok(Some(u)) = found {
                post(move || {
                    if TOLD.with(|t| t.replace(u.version.clone())) != u.version {
                        crate::tray::tell(&format!("Velvet Desktop {}", u.version), "Hay una versión nueva. Pulsa aquí para ver qué trae e instalarla.");
                    }
                });
            }
        });
    };
    timer(60_000, false, look);
    timer(24 * 3600 * 1000, true, look);
}

#[test]
fn only_our_newer_installer() {
    assert!(newer("v2.0.1", "2.0.0") && newer("2.1", "2.0.9") && !newer("2.0.0", "2.0.0") && !newer("1.9.9", "2.0.0"));
    assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    let r = |url: &str, digest: &str| serde_json::json!({ "tag_name": "v9.0.0", "assets": [{ "name": "VelvetDesktop_Setup_9.0.0_x64.exe", "browser_download_url": url, "size": 10, "digest": digest }] });
    let ours = "https://github.com/WormSlice/VelvetDesktop/releases/download/v9.0.0/VelvetDesktop_Setup_9.0.0_x64.exe";
    assert_eq!(read(&r(ours, "sha256:AB")).unwrap().sha, "ab");
    assert!(read(&r("https://otro.example/VelvetDesktop_Setup_9.0.0_x64.exe", "sha256:ab")).is_none());
    assert!(read(&r(ours, "")).is_none(), "without its hash it is not installed");
}

/// Needs the network: `cargo test -p velvet-shell --lib -- --ignored`. Only the first bytes are asked for.
#[test]
#[ignore]
fn the_published_installer_arrives() {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let u = read(&serde_json::from_slice(&http::get(&url).unwrap()).unwrap()).expect("an installer with its hash");
    let mut first = vec![];
    let _ = http::fetch(&u.url, |p, _| {
        first.extend_from_slice(p);
        first.len() < 2
    });
    assert_eq!(&first[..2], b"MZ");
    assert!(check(false).is_ok() && check(true).is_ok());
}
