//! The installed programs and the icons of anything, read by workers and kept in memory.
use crate::world::{self, Topic};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use velvet_gfx::image::Pixels;
use velvet_gfx::window::post;
use velvet_gfx::{Color, Image};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{GUID, HSTRING, Interface, Result};

#[derive(Clone, Debug, Default)]
pub struct App {
    pub name: String,
    /// What Windows calls it: the AUMID, or the path of the program.
    pub id: String,
    /// The program it opens, if it is a classic one.
    pub target: String,
}

impl App {
    /// Something `icon` and `launch` understand.
    pub fn path(&self) -> String {
        format!("shell:AppsFolder\\{}", self.id)
    }
}

/// For the workers that name windows.
pub static INDEX: Mutex<Vec<App>> = Mutex::new(vec![]);

thread_local! {
    static APPS: RefCell<Rc<Vec<App>>> = Default::default();
    static ICONS: RefCell<HashMap<String, Option<(Image, Color)>>> = Default::default();
    static ASKED: RefCell<HashSet<String>> = Default::default();
    static WORKER: RefCell<Option<Sender<(String, u32)>>> = const { RefCell::new(None) };
}

pub fn all() -> Rc<Vec<App>> {
    APPS.with(|a| a.borrow().clone())
}

pub fn start() {
    refresh();
    // New and removed programs show up without restarting.
    velvet_gfx::window::timer(5 * 60_000, true, refresh);
}

pub fn refresh() {
    std::thread::spawn(|| {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let mut v = list().unwrap_or_default();
        v.sort_by_key(|a| a.name.to_lowercase());
        v.dedup_by(|a, b| a.id == b.id);
        *INDEX.lock().unwrap() = v.clone();
        post(move || {
            APPS.with(|a| *a.borrow_mut() = Rc::new(v));
            world::notify(Topic::Windows);
        });
    });
}

fn take(s: windows_core::PWSTR) -> String {
    unsafe {
        let t = s.to_string().unwrap_or_default();
        CoTaskMemFree(Some(s.0 as _));
        t
    }
}

fn list() -> Result<Vec<App>> {
    // System.Link.TargetParsingPath
    const TARGET: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0xb9b4b3fc_2b51_4a42_b5d8_324146afcf25), pid: 2 };
    unsafe {
        let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
        let e: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
        let mut out = vec![];
        loop {
            let (mut one, mut n) = ([None], 0);
            if e.Next(&mut one, Some(&mut n)).is_err() || n == 0 {
                return Ok(out);
            }
            let Some(i) = one[0].take() else { return Ok(out) };
            let (Ok(name), Ok(id)) = (i.GetDisplayName(SIGDN_NORMALDISPLAY), i.GetDisplayName(SIGDN_PARENTRELATIVEPARSING)) else { continue };
            let target = i.cast::<IShellItem2>().and_then(|i| i.GetString(&TARGET)).map(|s| take(s)).unwrap_or_default();
            let (name, id) = (take(name), take(id));
            // Web pages and help files that installers leave around.
            let low = target.to_lowercase();
            if low.starts_with("http") || [".url", ".chm", ".txt", ".html", ".htm", ".pdf"].iter().any(|e| low.ends_with(e)) {
                continue;
            }
            out.push(App { name, id, target });
        }
    }
}

/// The icon of a file, folder, program or `shell:` name; None until the worker brings it (then `Topic::Windows`).
pub fn icon(path: &str) -> Option<Image> {
    icon_and_color(path).map(|i| i.0)
}

/// Also its main colour.
pub fn icon_and_color(path: &str) -> Option<(Image, Color)> {
    if path.is_empty() {
        return None;
    }
    if let Some(i) = ICONS.with(|m| m.borrow().get(path).cloned()) {
        return i;
    }
    if ASKED.with(|a| a.borrow_mut().insert(path.to_owned())) {
        ask(path.to_owned(), 0);
    }
    None
}

/// The icon a window gives itself, for programs that hide their file.
pub fn window_icon(h: HWND) -> Option<Image> {
    let key = format!("hwnd:{}", h.0 as usize);
    if let Some(i) = ICONS.with(|m| m.borrow().get(&key).cloned()) {
        return i.map(|i| i.0);
    }
    if ASKED.with(|a| a.borrow_mut().insert(key.clone())) {
        ask(key, 0);
    }
    None
}

/// A picture file as an icon-sized image (photos, covers).
pub fn thumbnail(path: &str, size: u32) -> Option<Image> {
    let key = format!("{path}?{size}");
    if let Some(i) = ICONS.with(|m| m.borrow().get(&key).cloned()) {
        return i.map(|i| i.0);
    }
    if ASKED.with(|a| a.borrow_mut().insert(key.clone())) {
        ask(key, size);
    }
    None
}

fn ask(key: String, size: u32) {
    WORKER.with(|w| {
        let mut w = w.borrow_mut();
        let tx = w.get_or_insert_with(|| {
            let (tx, rx) = channel::<(String, u32)>();
            let rx = Arc::new(Mutex::new(rx));
            // Two workers: one icon on a slow drive does not hold the rest.
            for _ in 0..2 {
                let rx = rx.clone();
                std::thread::spawn(move || {
                    unsafe {
                        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                    }
                    loop {
                        let Ok((key, size)) = rx.lock().unwrap().recv() else { return };
                        let p = match key.strip_prefix("hwnd:") {
                            Some(h) => from_window(HWND(h.parse::<usize>().unwrap_or(0) as _)),
                            None => {
                                let path = key.rsplit_once('?').filter(|_| size > 0).map_or(key.as_str(), |k| k.0);
                                // The shell sometimes answers "not yet" the first time.
                                (0..4).find_map(|i| {
                                    std::thread::sleep(std::time::Duration::from_millis(i * 120));
                                    load(path, size).ok()
                                })
                            }
                        };
                        let c = p.as_ref().map(|p| p.accent());
                        post(move || {
                            let img = p.zip(c).and_then(|(p, c)| Some((Image::from_pixels(&crate::gpu(), &p).ok()?, c)));
                            ICONS.with(|m| m.borrow_mut().insert(key, img));
                            world::notify(Topic::Windows);
                        });
                    }
                });
            }
            tx
        });
        let _ = tx.send((key, size));
    });
}

/// `size` 0 = icon, else thumbnail with that longest side.
fn load(path: &str, size: u32) -> Result<Pixels> {
    unsafe {
        let f: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(path.replace('/', "\\")), None)?;
        let (n, flags) = if size == 0 { (96, SIIGBF_ICONONLY) } else { (size as i32, SIIGBF_RESIZETOFIT) };
        let b = f.GetImage(SIZE { cx: n, cy: n }, flags)?;
        let p = pixels(b);
        let _ = DeleteObject(b.into());
        p.map(|p| if size == 0 { unframe(p) } else { p }).ok_or_else(windows_core::Error::empty)
    }
}

/// Windows centres small old icons inside a white frame: only the icon is wanted.
fn unframe(p: Pixels) -> Pixels {
    let (w, h) = (p.w as usize, p.h as usize);
    let solid = |x: usize, y: usize| p.data[(y * w + x) * 4 + 3] > 40;
    let edge = |d: usize| [(w / 3, d), (w / 3, h - 1 - d), (d, h / 3), (w - 1 - d, h / 3)];
    if w < 48 || h < 48 || !(0..3).any(|d| edge(d).iter().all(|q| solid(q.0, q.1))) || edge(6).iter().any(|q| solid(q.0, q.1)) {
        return p;
    }
    let inside: Vec<(usize, usize)> = (6..h - 6).flat_map(|y| (6..w - 6).map(move |x| (x, y))).filter(|q| solid(q.0, q.1)).collect();
    let (Some(x0), Some(x1)) = (inside.iter().map(|q| q.0).min(), inside.iter().map(|q| q.0).max()) else { return p };
    let (y0, y1) = (inside.iter().map(|q| q.1).min().unwrap_or(0), inside.iter().map(|q| q.1).max().unwrap_or(0));
    let n = (x1 - x0).max(y1 - y0) + 1;
    let (left, top) = (((x0 + x1 + 1 - n) / 2).min(w - n), ((y0 + y1 + 1 - n) / 2).min(h - n));
    let data = (top..top + n).flat_map(|y| p.data[(y * w + left) * 4..(y * w + left + n) * 4].iter().copied()).collect();
    Pixels { w: n as u32, h: n as u32, data }
}

#[test]
fn only_framed_icons_are_cut() {
    let make = |frame: bool| {
        let mut p = Pixels { w: 96, h: 96, data: vec![0; 96 * 96 * 4] };
        for y in 0..96usize {
            for x in 0..96usize {
                let ring = x < 2 || y < 2 || x > 93 || y > 93;
                if (frame && ring) || ((30..60).contains(&x) && (40..60).contains(&y)) {
                    p.data[(y * 96 + x) * 4 + 3] = 255;
                }
            }
        }
        unframe(p)
    };
    assert_eq!((make(true).w, make(true).h, make(true).data.len()), (30, 30, 3600));
    assert_eq!(make(false).w, 96);
}

pub fn pixels(b: HBITMAP) -> Option<Pixels> {
    unsafe {
        let mut i = BITMAP::default();
        GetObjectW(b.into(), size_of::<BITMAP>() as i32, Some(&mut i as *mut _ as _));
        let (w, h) = (i.bmWidth, i.bmHeight.abs());
        if w <= 0 || h <= 0 {
            return None;
        }
        let mut info = BITMAPINFO::default();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        };
        let mut data = vec![0u8; (w * h * 4) as usize];
        let dc = GetDC(None);
        let n = GetDIBits(dc, b, 0, h as u32, Some(data.as_mut_ptr() as _), &mut info, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        if n == 0 {
            return None;
        }
        // Old icons and thumbnails come without transparency.
        if data.as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
            data.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p[3] = 255);
        }
        Some(Pixels { w: w as u32, h: h as u32, data })
    }
}

fn from_window(h: HWND) -> Option<Pixels> {
    unsafe {
        let mut r = 0usize;
        SendMessageTimeoutW(h, WM_GETICON, WPARAM(ICON_BIG as usize), LPARAM(0), SMTO_ABORTIFHUNG, 300, Some(&mut r));
        if r == 0 {
            r = GetClassLongPtrW(h, GCLP_HICON);
        }
        if r == 0 {
            return None;
        }
        from_icon(HICON(r as _))
    }
}

pub fn from_icon(icon: HICON) -> Option<Pixels> {
    unsafe {
        let mut i = ICONINFO::default();
        GetIconInfo(icon, &mut i).ok()?;
        let p = pixels(i.hbmColor);
        let _ = DeleteObject(i.hbmColor.into());
        let _ = DeleteObject(i.hbmMask.into());
        p.map(|mut p| {
            // Icons keep plain colour; the engine wants it multiplied by the transparency.
            for q in p.data.as_chunks_mut::<4>().0 {
                let a = q[3] as u32;
                (q[0], q[1], q[2]) = ((q[0] as u32 * a / 255) as u8, (q[1] as u32 * a / 255) as u8, (q[2] as u32 * a / 255) as u8);
            }
            p
        })
    }
}

/// AUMID of a window, if it set one.
pub fn aumid_of(h: HWND) -> Option<String> {
    const ID: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0x9F4C2855_9F79_4B39_A8D0_E1D42DE1D5F3), pid: 5 };
    unsafe {
        let s: IPropertyStore = SHGetPropertyStoreForWindow(h).ok()?;
        let v = s.GetValue(&ID).ok()?.to_string();
        (!v.is_empty()).then_some(v)
    }
}

/// "Bloc de notas" for `notepad.exe`: what the file says about itself.
pub fn file_name_of(exe: &Path) -> String {
    use windows::Win32::Storage::FileSystem::*;
    let stem = exe.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let read = || -> Option<String> {
        unsafe {
            let f = HSTRING::from(exe.as_os_str());
            let n = GetFileVersionInfoSizeW(&f, None);
            let mut b = vec![0u8; n as usize];
            GetFileVersionInfoW(&f, None, n, b.as_mut_ptr() as _).ok()?;
            let (mut p, mut len) = (std::ptr::null_mut(), 0);
            VerQueryValueW(b.as_ptr() as _, windows_core::w!("\\VarFileInfo\\Translation"), &mut p, &mut len).as_bool().then_some(())?;
            if len < 4 {
                return None;
            }
            let t = std::slice::from_raw_parts(p as *const u16, 2);
            let q = HSTRING::from(format!("\\StringFileInfo\\{:04x}{:04x}\\FileDescription", t[0], t[1]));
            VerQueryValueW(b.as_ptr() as _, &q, &mut p, &mut len).as_bool().then_some(())?;
            let s = String::from_utf16_lossy(std::slice::from_raw_parts(p as *const u16, len.saturating_sub(1) as usize));
            (!s.trim().is_empty()).then(|| s.trim().to_owned())
        }
    };
    read().unwrap_or(stem)
}

/// Opens an app by its id, letting it come to the front.
pub fn launch(app_or_path: &str) {
    crate::tasks::let_others_come_forward();
    crate::open(app_or_path);
}
