use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

/// Same order as in the files of 1.x.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Kind {
    App = 0,
    Web,
    WebAudio,
    Url,
    Bizhawk,
    Unity,
    Godot,
    Video,
    Gif,
    UnityAudio,
    VideoStream,
    Picture,
    /// Drawn by our own shaders (2.0).
    Scene = 100,
}

impl Kind {
    pub fn of(n: i32) -> Kind {
        use Kind::*;
        [App, Web, WebAudio, Url, Bizhawk, Unity, Godot, Video, Gif, UnityAudio, VideoStream, Picture]
            .get(n.max(0) as usize)
            .copied()
            .unwrap_or(if n == 100 { Scene } else { App })
    }

    pub fn from_file(p: &Path) -> Option<Kind> {
        let e = p.extension()?.to_str()?.to_ascii_lowercase();
        Some(match e.as_str() {
            "mp4" | "webm" | "mkv" | "mov" | "wmv" | "avi" | "m4v" | "flv" | "3gp" | "ts" | "mpg" | "mpeg" => Kind::Video,
            "gif" | "apng" => Kind::Gif,
            "jpg" | "jpeg" | "png" | "bmp" | "webp" | "tif" | "tiff" | "jfif" | "heic" | "avif" => Kind::Picture,
            "exe" => Kind::App,
            _ => return None,
        })
    }

    pub fn label(self) -> &'static str {
        match self {
            Kind::Video | Kind::VideoStream => "Vídeo",
            Kind::Gif => "GIF",
            Kind::Picture => "Imagen",
            Kind::Scene => "Animado",
            Kind::Web | Kind::WebAudio | Kind::Url => "Web",
            _ => "Programa",
        }
    }

    /// Runs outside, in its own window.
    pub fn is_program(self) -> bool {
        matches!(self, Kind::App | Kind::Bizhawk | Kind::Unity | Kind::Godot | Kind::UnityAudio)
    }

    pub fn is_web(self) -> bool {
        matches!(self, Kind::Web | Kind::WebAudio | Kind::Url)
    }
}

/// `LivelyInfo.json`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Info {
    pub app_version: Option<String>,
    pub title: Option<String>,
    pub thumbnail: Option<String>,
    pub desc: Option<String>,
    pub author: Option<String>,
    pub license: Option<String>,
    pub contact: Option<String>,
    #[serde(rename = "Type")]
    pub kind: i32,
    pub file_name: Option<String>,
    pub arguments: Option<String>,
    pub is_absolute_path: bool,
    pub tags: Option<Vec<String>>,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

#[derive(Clone, Debug)]
pub struct Wallpaper {
    /// Folder of the wallpaper; for scenes, `scene:<id>`.
    pub dir: PathBuf,
    pub info: Info,
    pub kind: Kind,
    pub title: String,
    pub author: String,
    /// The picture, video or program itself; for scenes, the scene's id.
    pub file: PathBuf,
    pub thumb: Option<PathBuf>,
}

impl Wallpaper {
    pub fn open(dir: &Path) -> Option<Wallpaper> {
        let info: Info = serde_json::from_str(&crate::store::read(&dir.join("LivelyInfo.json"))?).ok()?;
        let name = info.file_name.clone().unwrap_or_default();
        let kind = Kind::of(info.kind);
        let file = if info.is_absolute_path || kind == Kind::Url { PathBuf::from(&name) } else { dir.join(&name) };
        let title = info.title.clone().filter(|t| !t.is_empty()).unwrap_or_else(|| dir.file_name().unwrap_or_default().to_string_lossy().into());
        let thumb = info.thumbnail.as_ref().filter(|t| !t.is_empty()).map(|t| dir.join(t)).filter(|t| t.exists());
        Some(Wallpaper { dir: dir.into(), kind, title, author: info.author.clone().unwrap_or_default(), file, thumb, info })
    }

    pub fn scene(id: &str, title: &str) -> Wallpaper {
        Wallpaper {
            dir: format!("scene:{id}").into(),
            info: Info::default(),
            kind: Kind::Scene,
            title: title.into(),
            author: crate::COMPANY.into(),
            file: id.into(),
            thumb: None,
        }
    }

    /// How the layout file refers to it.
    pub fn key(&self) -> String {
        self.dir.to_string_lossy().into_owned()
    }

    pub fn usable(&self) -> bool {
        self.kind == Kind::Scene || (!self.kind.is_web() && self.file.exists())
    }
}

/// Everything in the library folder. Web wallpapers of 1.x stay on disk but are not listed.
pub fn scan(library: &Path) -> Vec<Wallpaper> {
    let mut all = vec![];
    for sub in ["wallpapers", "SaveData/wptmp"] {
        let Ok(rd) = std::fs::read_dir(library.join(sub)) else { continue };
        for e in rd.flatten() {
            if let Some(w) = Wallpaper::open(&e.path())
                && w.usable()
            {
                let when = e.metadata().and_then(|m| m.created()).unwrap_or(std::time::UNIX_EPOCH);
                all.push((when, w));
            }
        }
    }
    all.sort_by_key(|x| std::cmp::Reverse(x.0));
    all.into_iter().map(|x| x.1).collect()
}

fn new_dir(library: &Path) -> std::io::Result<PathBuf> {
    let base = library.join("wallpapers");
    for n in 0.. {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_micros() as u64 + n;
        let d = base.join(format!("v{t:x}"));
        if !d.exists() {
            std::fs::create_dir_all(&d)?;
            return Ok(d);
        }
    }
    unreachable!()
}

/// Copies a picture, video, GIF or program into the library.
pub fn import(library: &Path, file: &Path) -> std::io::Result<Wallpaper> {
    let kind = Kind::from_file(file).ok_or_else(|| std::io::Error::other("Este tipo de archivo no sirve como fondo"))?;
    let title = file.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let dir = new_dir(library)?;
    let mut info = Info { title: Some(title), kind: kind as i32, app_version: Some(crate::VERSION.into()), ..Default::default() };
    if kind == Kind::App {
        // A program needs the files around it, so it stays where it is.
        info.file_name = Some(file.to_string_lossy().into_owned());
        info.is_absolute_path = true;
    } else {
        let name = file.file_name().unwrap_or_default();
        if let Err(e) = std::fs::copy(file, dir.join(name)) {
            let _ = std::fs::remove_dir_all(&dir);
            return Err(e);
        }
        info.file_name = Some(name.to_string_lossy().into_owned());
    }
    write_info(&dir, &info)?;
    Wallpaper::open(&dir).ok_or_else(|| std::io::Error::other("No se pudo leer el fondo importado"))
}

pub fn write_info(dir: &Path, info: &Info) -> std::io::Result<()> {
    crate::store::write(&dir.join("LivelyInfo.json"), &serde_json::to_string_pretty(info)?)
}

/// Unpacks a shared wallpaper (.zip with LivelyInfo.json at its root) with the tar that comes with Windows.
pub fn import_zip(library: &Path, zip: &Path) -> std::io::Result<Wallpaper> {
    use std::os::windows::process::CommandExt;
    let dir = new_dir(library)?;
    let tar = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_default()).join("System32/tar.exe");
    let ok = std::process::Command::new(tar).arg("-xf").arg(zip).arg("-C").arg(&dir).creation_flags(0x0800_0000).status()?.success();
    match Wallpaper::open(&dir).filter(|w| ok && w.usable()) {
        Some(w) => Ok(w),
        None => {
            let _ = std::fs::remove_dir_all(&dir);
            Err(std::io::Error::other("El archivo no contiene un fondo compatible"))
        }
    }
}

/// Packs a wallpaper to share it.
pub fn export_zip(w: &Wallpaper, zip: &Path) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    let tar = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_default()).join("System32/tar.exe");
    let ok = std::process::Command::new(tar).arg("-a").arg("-cf").arg(zip).arg("-C").arg(&w.dir).arg(".").creation_flags(0x0800_0000).status()?;
    if ok.success() { Ok(()) } else { Err(std::io::Error::other("No se pudo crear el archivo")) }
}

/// Removes a wallpaper folder with `how`, only when it really is inside the library.
pub fn delete(library: &Path, w: &Wallpaper, how: impl Fn(&Path) -> std::io::Result<()>) -> std::io::Result<()> {
    let (lib, dir) = (library.canonicalize()?, w.dir.canonicalize()?);
    if dir == lib || !dir.starts_with(&lib) || !dir.join("LivelyInfo.json").exists() {
        return Err(std::io::Error::other("El fondo no está en la biblioteca"));
    }
    how(&w.dir)
}

#[test]
fn import_and_delete_stay_inside_the_library() {
    let base = std::env::temp_dir().join(format!("velvet-lib-{}", std::process::id()));
    let lib = base.join("Library");
    std::fs::create_dir_all(&lib).unwrap();
    let pic = base.join("mar.png");
    std::fs::write(&pic, b"x").unwrap();
    let w = import(&lib, &pic).unwrap();
    assert_eq!((w.kind, w.title.as_str()), (Kind::Picture, "mar"));
    assert_eq!(scan(&lib).len(), 1);
    // A folder outside the library is never removed.
    let out = base.join("otro");
    std::fs::create_dir_all(&out).unwrap();
    write_info(&out, &w.info).unwrap();
    let erase = |p: &Path| std::fs::remove_dir_all(p);
    assert!(delete(&lib, &Wallpaper { dir: out.clone(), ..w.clone() }, erase).is_err());
    assert!(out.exists());
    delete(&lib, &w, erase).unwrap();
    assert!(scan(&lib).is_empty() && pic.exists());
    let zip = base.join("w.zip");
    let w = import(&lib, &pic).unwrap();
    export_zip(&w, &zip).unwrap();
    assert_eq!(import_zip(&lib, &zip).unwrap().title, "mar");
    assert!(import_zip(&lib, &pic).is_err());
    std::fs::remove_dir_all(base).unwrap();
}
