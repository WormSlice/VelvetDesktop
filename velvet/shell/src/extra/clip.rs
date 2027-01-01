//! What was copied: texts, pictures and files. Only what is pinned is written to the disk.
use super::*;
use crate::{apps, tasks};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};
use velvet_gfx::controls::{Scroll, TextField};
use velvet_gfx::image::{Pixels, save_pixels};
use velvet_gfx::{Align, Font, Image, VAlign, ui};
use windows::Win32::Graphics::Gdi::HBITMAP;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::*;
use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};
use windows_core::w;

const MOST: usize = 60;
/// A picture of a whole screen takes 8 MB or more.
const MOST_PICTURES: usize = 10;
const FILE: &str = "clipboard.json";

#[derive(Clone, PartialEq)]
enum What {
    Text(Rc<str>),
    Files(Rc<[String]>),
    Picture(Rc<Shot>),
}

struct Shot {
    px: Pixels,
    img: Option<Image>,
}

impl PartialEq for Shot {
    fn eq(&self, o: &Shot) -> bool {
        (self.px.w, self.px.h) == (o.px.w, o.px.h) && self.px.data == o.px.data
    }
}

/// The same, as it comes from the worker.
enum Raw {
    Text(String),
    Files(Vec<String>),
    Picture(Pixels),
}

#[derive(Clone)]
struct Item {
    id: u64,
    what: What,
    at: Instant,
    pinned: bool,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    id: u64,
    text: Option<String>,
    files: Vec<String>,
}

thread_local! {
    static ITEMS: RefCell<Vec<Item>> = const { RefCell::new(vec![]) };
    static READY: Cell<bool> = const { Cell::new(false) };
    /// Who had the keyboard when it opened.
    static FRONT: Cell<isize> = const { Cell::new(0) };
}

static SEEN: AtomicU32 = AtomicU32::new(0);

/// From the thread of the hooks: Windows counts the changes, asking costs nothing.
pub fn tick() {
    let n = unsafe { GetClipboardSequenceNumber() };
    if SEEN.swap(n, Relaxed) != n {
        crate::sys::spawn(|| {
            if let Some(r) = read() {
                post(move || add(r));
            }
        });
    }
}

/// The mod is off: nothing stays but what is pinned.
pub fn forget() {
    SEEN.store(0, Relaxed);
    ITEMS.with(|i| i.borrow_mut().clear());
    READY.set(false);
}

/// Waits a little if another program has it open.
fn with_clipboard<R>(f: impl FnOnce() -> Option<R>) -> Option<R> {
    for i in 0..8 {
        if i > 0 {
            std::thread::sleep(Duration::from_millis(20));
        }
        if unsafe { OpenClipboard(None) }.is_ok() {
            let r = f();
            unsafe {
                let _ = CloseClipboard();
            }
            return r;
        }
    }
    None
}

fn bytes(format: u32) -> Option<Vec<u8>> {
    unsafe {
        let m = HGLOBAL(GetClipboardData(format).ok()?.0);
        let p = GlobalLock(m) as *const u8;
        if p.is_null() {
            return None;
        }
        let v = std::slice::from_raw_parts(p, GlobalSize(m)).to_vec();
        let _ = GlobalUnlock(m);
        Some(v)
    }
}

/// Password managers mark what nobody should keep.
fn is_private() -> bool {
    unsafe {
        let named = |n| RegisterClipboardFormatW(n);
        let has = |f: u32| IsClipboardFormatAvailable(f).is_ok();
        let allowed = named(w!("CanIncludeInClipboardHistory"));
        has(named(w!("ExcludeClipboardContentFromMonitorProcessing"))) || has(named(w!("Clipboard Viewer Ignore"))) || (has(allowed) && bytes(allowed).is_none_or(|b| b.iter().take(4).all(|x| *x == 0)))
    }
}

const TEXT: u32 = 13;
const BITMAP: u32 = 2;
const DIB: u32 = 8;
const DROP: u32 = 15;

fn read() -> Option<Raw> {
    with_clipboard(|| unsafe {
        if is_private() {
            return None;
        }
        let has = |f: u32| IsClipboardFormatAvailable(f).is_ok();
        if has(TEXT) {
            let b = bytes(TEXT)?;
            let t: Vec<u16> = b.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|c| *c != 0).collect();
            let t = String::from_utf16_lossy(&t);
            return (!t.trim().is_empty() && t.len() < 1 << 20).then_some(Raw::Text(t));
        }
        if has(DROP) {
            let d = HDROP(GetClipboardData(DROP).ok()?.0);
            let files = (0..DragQueryFileW(d, u32::MAX, None))
                .map(|i| {
                    let mut b = vec![0u16; DragQueryFileW(d, i, None) as usize + 1];
                    let n = DragQueryFileW(d, i, Some(&mut b)) as usize;
                    String::from_utf16_lossy(&b[..n])
                })
                .collect();
            return Some(Raw::Files(files));
        }
        if has(BITMAP) {
            let mut p = apps::pixels(HBITMAP(GetClipboardData(BITMAP).ok()?.0))?;
            p.data.as_chunks_mut::<4>().0.iter_mut().for_each(|q| q[3] = 255);
            return ((p.w * p.h) < 40_000_000).then_some(Raw::Picture(p));
        }
        None
    })
}

/// Puts the new one first, without repeating what was already there, and lets the oldest go.
fn insert(items: &mut Vec<Item>, what: What) {
    let old = items.iter().position(|i| i.what == what).map(|i| items.remove(i));
    let id = old.as_ref().map_or_else(|| items.iter().map(|i| i.id).max().unwrap_or(0) + 1, |o| o.id);
    items.insert(0, Item { id, what, at: Instant::now(), pinned: old.is_some_and(|o| o.pinned) });
    let (mut n, mut pictures) = (0, 0);
    items.retain(|i| {
        let pic = matches!(i.what, What::Picture(_));
        if !i.pinned {
            n += 1;
            pictures += pic as usize;
        }
        i.pinned || (n <= MOST && (!pic || pictures <= MOST_PICTURES))
    });
}

fn add(r: Raw) {
    load();
    let what = match r {
        Raw::Text(t) => What::Text(t.into()),
        Raw::Files(f) => What::Files(f.into()),
        Raw::Picture(px) => What::Picture(Rc::new(Shot { img: Image::from_pixels(&crate::gpu(), &px).ok(), px })),
    };
    ITEMS.with(|i| insert(&mut i.borrow_mut(), what));
    popup::redraw("clipboard");
}

// ---------- What is pinned ----------

fn picture_of(id: u64) -> PathBuf {
    velvet_core::data_dir().join("clipboard").join(format!("{id}.png"))
}

fn load() {
    if READY.replace(true) {
        return;
    }
    let list = velvet_core::load::<Vec<Saved>>(FILE);
    let items = list.into_iter().filter_map(|s| {
        let what = if let Some(t) = s.text {
            What::Text(t.into())
        } else if !s.files.is_empty() {
            What::Files(s.files.into())
        } else {
            let px = Pixels::load(&crate::gpu().wic, &picture_of(s.id), 16384).ok()?;
            What::Picture(Rc::new(Shot { img: Image::from_pixels(&crate::gpu(), &px).ok(), px }))
        };
        Some(Item { id: s.id, what, at: Instant::now(), pinned: true })
    });
    ITEMS.with(|i| i.borrow_mut().extend(items));
}

fn save() {
    let list: Vec<Saved> = ITEMS.with(|i| {
        let pins = i.borrow();
        pins.iter().filter(|i| i.pinned).map(|i| Saved {
            id: i.id,
            text: if let What::Text(t) = &i.what { Some(t.to_string()) } else { None },
            files: if let What::Files(f) = &i.what { f.to_vec() } else { vec![] },
        }).collect()
    });
    if let Err(e) = velvet_core::save(FILE, &list) {
        crate::log(&format!("portapapeles: {e}"));
    }
}

fn pin(id: u64, on: bool) {
    ITEMS.with(|i| {
        if let Some(i) = i.borrow_mut().iter_mut().find(|i| i.id == id) {
            i.pinned = on;
            if let What::Picture(p) = &i.what {
                let f = picture_of(id);
                if on {
                    let _ = std::fs::create_dir_all(f.parent().unwrap());
                    if let Err(e) = save_pixels(&crate::gpu().wic, &p.px, &f) {
                        crate::log(&format!("portapapeles: {e}"));
                    }
                } else {
                    let _ = std::fs::remove_file(f);
                }
            }
        }
    });
    save();
}

fn remove(id: u64) {
    if ITEMS.with(|i| i.borrow().iter().any(|i| i.id == id && i.pinned)) {
        pin(id, false);
    }
    ITEMS.with(|i| i.borrow_mut().retain(|i| i.id != id));
}

// ---------- Back to the clipboard ----------

fn give(format: u32, data: &[u8]) -> bool {
    unsafe {
        let Ok(m) = GlobalAlloc(GMEM_MOVEABLE, data.len()) else { return false };
        let p = GlobalLock(m) as *mut u8;
        if p.is_null() {
            return false;
        }
        p.copy_from_nonoverlapping(data.as_ptr(), data.len());
        let _ = GlobalUnlock(m);
        SetClipboardData(format, Some(HANDLE(m.0))).is_ok() // the clipboard owns it now
    }
}

/// A picture as every program understands it: rows from the bottom up.
fn dib(p: &Pixels) -> Vec<u8> {
    let mut v = Vec::with_capacity(40 + p.data.len());
    for n in [40, p.w, p.h, 1 | 32 << 16, 0, p.data.len() as u32, 0, 0, 0, 0] {
        v.extend_from_slice(&n.to_le_bytes());
    }
    p.data.chunks_exact(p.w as usize * 4).rev().for_each(|row| v.extend_from_slice(row));
    v
}

/// Names of files, as Explorer leaves them.
fn drop_files(files: &[String]) -> Vec<u8> {
    let mut v: Vec<u8> = [20u32, 0, 0, 0, 1].iter().flat_map(|n| n.to_le_bytes()).collect();
    for f in files {
        v.extend(f.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
    }
    v.extend([0, 0]);
    v
}

pub fn put_picture(p: &Pixels) -> bool {
    let data = dib(p);
    with_clipboard(|| {
        let _ = unsafe { EmptyClipboard() };
        give(DIB, &data).then_some(())
    })
    .is_some()
}

fn put(w: &What) {
    match w {
        What::Text(t) => velvet_gfx::controls::copy(t),
        What::Picture(p) => {
            put_picture(&p.px);
        }
        What::Files(f) => {
            let data = drop_files(f);
            with_clipboard(|| {
                let _ = unsafe { EmptyClipboard() };
                give(DROP, &data).then_some(())
            });
        }
    }
}

/// Into the program that was in front.
fn paste(w: What) {
    put(&w);
    popup::close_all();
    let h = FRONT.get();
    if h != 0 && wins::is_app_window(HWND(h as _)) {
        tasks::activate(h);
        window::timer(90, false, move || {
            if unsafe { GetForegroundWindow() }.0 as isize == h {
                tasks::press(&[VK_CONTROL, VK_V]);
            }
        });
    }
}

// ---------- The panel ----------

pub fn toggle() {
    let Some(m) = cfg(mods::CLIPBOARD) else { return tasks::press(&[VK_LWIN, VK_V]) };
    if popup::is_open("clipboard") {
        return popup::close("clipboard");
    }
    load();
    popup::close_all();
    FRONT.set(unsafe { GetForegroundWindow() }.0 as isize);
    on_screen("clipboard", 4, Skin::of_panel(&m), Box::new(Clips { find: TextField::default(), scroll: Scroll::default(), at: 0, fixed: None, first: true }), true);
}

pub struct Clips {
    find: TextField,
    scroll: Scroll,
    at: usize,
    /// Invented content.
    fixed: Option<Vec<Item>>,
    first: bool,
}

fn ago(t: Instant) -> String {
    match t.elapsed().as_secs() / 60 {
        0 => "Ahora".into(),
        m @ 1..=59 => format!("Hace {m} min"),
        m => format!("Hace {} h", m / 60),
    }
}

impl Clips {
    pub fn sample(_: &Mod) -> Clips {
        let item = |id, what, pinned| Item { id, what, at: Instant::now(), pinned };
        let list = vec![
            item(1, What::Text("Nos vemos el sábado a las seis en la entrada del museo.".into()), false),
            item(2, What::Text("#2F6F5E".into()), true),
            item(3, What::Files([r"C:\Fotos\Playa.jpg".to_string(), r"C:\Fotos\Faro.jpg".to_string()].into()), false),
            item(4, What::Text("Calle de la Luna, 14, 2.º izquierda".into()), false),
            item(5, What::Text("Pan, tomates, aceite, queso fresco y café para toda la semana.".into()), false),
        ];
        Clips { find: TextField::default(), scroll: Scroll::default(), at: 0, fixed: Some(list), first: false }
    }
}

const BODY: Font = Font::ui(13.0).wrap().lead(1.35);

fn height(ui: &Ui, i: &Item, w: f32) -> f32 {
    36.0 + match &i.what {
        What::Text(t) => {
            let start: String = t.trim().chars().take(400).collect();
            ui.c.measure(&start, &BODY, w).1.min(54.0)
        }
        What::Files(f) => f.len().min(3) as f32 * 19.0,
        What::Picture(p) => (p.px.h as f32 * w / p.px.w as f32).clamp(40.0, 130.0),
    }
}

impl Panel for Clips {
    fn size(&mut self, _: &mut Ui) -> (f32, f32) {
        (392.0, 540.0)
    }

    fn paint(&mut self, ui: &mut Ui, r: Rect, skin: &Skin) {
        let ink = skin.ink(&mut ui.c, r, 24.0);
        let mut b = r.inset(18.0);
        let head = b.cut_top(30.0);
        ui.c.text("Portapapeles", head, &Font::new("Segoe UI Variable Display", 19.0, 650), ink.text, Align::Left, VAlign::Middle);
        if ui.button(ui::id("clear"), rect(head.right() - 74.0, head.y, 74.0, 28.0), "Vaciar", "", velvet_gfx::controls::Kind::Plain, ink) && self.fixed.is_none() {
            ITEMS.with(|i| i.borrow_mut().retain(|i| i.pinned));
        }
        b.cut_top(10.0);
        let f = b.cut_top(38.0);
        ui.c.fill(f, 12.0, ink.fill());
        ui.c.icon("\u{E721}", rect(f.x + 12.0, f.y, 16.0, f.h), 13.0, ink.soft());
        if std::mem::take(&mut self.first) {
            ui.take_focus(ui::id("find"));
        }
        let e = ui.field(ui::id("find"), rect(f.x + 38.0, f.y, f.w - 50.0, f.h), &mut self.find, "Busca en lo que copiaste", &Font::ui(13.5), ink);
        b.cut_top(10.0);

        let want = self.find.text.to_lowercase();
        let mut list: Vec<Item> = self.fixed.clone().unwrap_or_else(|| ITEMS.with(|i| i.borrow().clone()));
        list.retain(|i| match &i.what {
            _ if want.is_empty() => true,
            What::Text(t) => t.to_lowercase().contains(&want),
            What::Files(f) => f.iter().any(|f| f.to_lowercase().contains(&want)),
            What::Picture(_) => false,
        });
        list.sort_by_key(|i| !i.pinned);
        if e.changed {
            self.at = 0;
        }
        let n = list.len();
        if n == 0 {
            let t = if want.is_empty() { "Lo que copies aparecerá aquí" } else { "Nada coincide" };
            ui.c.text(t, b, &Font::ui(13.5), ink.soft(), Align::Center, VAlign::Middle);
            return;
        }
        if ui.key(VK_DOWN.0) {
            self.at += 1;
        }
        if ui.key(VK_UP.0) {
            self.at = self.at.saturating_sub(1);
        }
        self.at = self.at.min(n - 1);
        let heights: Vec<f32> = list.iter().map(|i| height(ui, i, b.w - 28.0)).collect();
        if ui.key(VK_DOWN.0) || ui.key(VK_UP.0) {
            let top: f32 = heights[..self.at].iter().map(|h| h + 8.0).sum();
            self.scroll.to = self.scroll.to.clamp((top + heights[self.at] - b.h).max(0.0), top);
        }
        let down = ui.scrolled(ui::id("clips"), &self.scroll);
        let mut y = b.y - down;
        let mut chosen = e.enter.then_some(self.at);
        ui.clip(b);
        for (k, i) in list.iter().enumerate() {
            let c = rect(b.x, y, b.w, heights[k]);
            y += heights[k] + 8.0;
            if !c.intersects(&b) {
                continue;
            }
            let (a, h, c) = ui.pressable(ui::id(("clip", i.id)), c);
            ui.c.fill(c, 14.0, ink.text.fade(0.065 + 0.05 * h));
            if k == self.at {
                ui.c.stroke(c.inset(0.75), 13.5, 1.5, ink.accent.fade(0.8));
            }
            let t = rect(c.x + 14.0, c.y + 9.0, c.w - 28.0, c.h - 34.0);
            match &i.what {
                What::Text(s) => {
                    ui.c.clip(t);
                    let start: String = s.trim().chars().take(400).collect();
                    ui.c.text(&start, rect(t.x, t.y, t.w, 400.0), &BODY, ink.text, Align::Left, VAlign::Top);
                    ui.c.unclip();
                }
                What::Files(f) => {
                    for (j, f) in f.iter().take(3).enumerate() {
                        let l = rect(t.x, t.y + j as f32 * 19.0, t.w, 19.0);
                        ui.c.icon("\u{E8A5}", rect(l.x, l.y, 14.0, l.h), 12.0, ink.soft());
                        ui.c.text(f.rsplit('\\').next().unwrap_or(f), rect(l.x + 22.0, l.y, l.w - 22.0, l.h), &Font::ui(13.0), ink.text, Align::Left, VAlign::Middle);
                    }
                }
                What::Picture(p) => {
                    if let Some(img) = &p.img {
                        ui.c.cover(img, t, 8.0, 1.0);
                    }
                }
            }
            let foot = rect(t.x, c.bottom() - 24.0, t.w, 18.0);
            let more = match &i.what {
                What::Files(f) if f.len() > 3 => format!("{} archivos", f.len()),
                What::Picture(p) => format!("{} × {}", p.px.w, p.px.h),
                _ if i.pinned => "Fijado".into(),
                _ => ago(i.at),
            };
            ui.c.text(&more, foot, &Font::ui(11.5), ink.soft(), Align::Left, VAlign::Middle);
            let mut inner = false;
            if h > 0.01 || i.pinned {
                let del = rect(foot.right() - 20.0, foot.y - 3.0, 24.0, 24.0);
                let p = ui.icon_button(ui::id(("pin", i.id)), del.shift(-28.0, 0.0), if i.pinned { "\u{E77A}" } else { "\u{E718}" }, 12.0, ink);
                let d = ui.icon_button(ui::id(("del", i.id)), del, "\u{E74D}", 12.0, ink);
                inner = p.hover || d.hover;
                if self.fixed.is_none() {
                    if p.clicked {
                        pin(i.id, !i.pinned);
                    }
                    if d.clicked {
                        remove(i.id);
                    }
                }
            }
            if a.clicked && !inner {
                chosen = Some(k);
            }
        }
        ui.unclip();
        let total = heights.iter().map(|h| h + 8.0).sum::<f32>() - 8.0;
        ui.scroll(ui::id("clips"), b, total, &mut self.scroll, ink);
        if let Some(i) = chosen.filter(|_| self.fixed.is_none()).and_then(|k| list.get(k)) {
            let w = i.what.clone();
            // The closure of a timer can run more than once; this one only does it the first time.
            let w = RefCell::new(Some(w));
            window::timer(0, false, move || {
                if let Some(w) = w.borrow_mut().take() {
                    paste(w);
                }
            });
        }
    }
}

#[test]
fn copying_again_moves_it_up_and_pins_never_leave() {
    let t = |s: &str| What::Text(s.into());
    let mut v = vec![];
    insert(&mut v, t("a"));
    v[0].pinned = true;
    insert(&mut v, t("b"));
    insert(&mut v, t("a"));
    assert!(v.len() == 2 && v[0].what == t("a") && v[0].pinned);
    (0..100).for_each(|i| insert(&mut v, t(&i.to_string())));
    assert!(v.len() == MOST + 1 && v.iter().any(|i| i.what == t("a")));
    let ids: std::collections::HashSet<u64> = v.iter().map(|i| i.id).collect();
    assert_eq!(ids.len(), v.len());
}

#[test]
fn a_picture_for_the_clipboard_goes_from_the_bottom_up() {
    let p = Pixels { w: 1, h: 2, data: vec![1, 2, 3, 255, 4, 5, 6, 255] };
    let d = dib(&p);
    assert_eq!((d.len(), &d[40..44], d[14]), (48, &[4u8, 5, 6, 255][..], 32));
}
