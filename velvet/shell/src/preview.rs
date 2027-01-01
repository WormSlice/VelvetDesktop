//! The windows of a program as little pictures, over its icon on the bar.
use crate::popup::{self, Panel};
use crate::skin::Skin;
use crate::tasks::{self, Item};
use std::cell::RefCell;
use std::collections::HashMap;
use velvet_gfx::image::Pixels;
use velvet_gfx::window::{self, post};
use velvet_gfx::{Align, Color, Font, Image, Rect, Ui, VAlign, rect, ui};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::Xps::{PRINT_WINDOW_FLAGS, PrintWindow};

const PICTURE: (f32, f32) = (208.0, 122.0);
const HEAD: f32 = 32.0;

thread_local! {
    static SHOTS: RefCell<HashMap<isize, Image>> = Default::default();
}

pub struct Previews {
    item: Item,
    asked: bool,
}

impl Previews {
    pub fn new(item: Item) -> Previews {
        Previews { item, asked: false }
    }
    /// For drawings without real windows.
    pub fn set_shot(h: isize, img: Image) {
        SHOTS.with(|s| s.borrow_mut().insert(h, img));
    }
}

pub fn has_mouse() -> bool {
    popup::window_of("windows").is_some_and(|w| {
        let mut p = POINT::default();
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut p);
        }
        w.rect().contains(p.x as f32, p.y as f32)
    })
}

/// Keeps how a window looks as it goes away, for when it is minimized.
pub fn keep(h: isize) {
    if let Some(p) = shoot(HWND(h as _), PICTURE)
        && let Ok(i) = Image::from_pixels(&crate::gpu(), &p)
    {
        SHOTS.with(|s| s.borrow_mut().insert(h, i));
    }
}

/// What a window shows right now, small. Minimized windows have nothing to give.
fn shoot(h: HWND, size: (f32, f32)) -> Option<Pixels> {
    let f = crate::wins::frame(h);
    if f.w < 40.0 || f.h < 40.0 {
        return None;
    }
    let k = (size.0 * 2.0 / f.w).max(size.1 * 2.0 / f.h).min(1.0);
    draw(h, f, k)
}

/// The last picture taken of a window.
pub fn shot(h: isize) -> Option<Image> {
    SHOTS.with(|s| s.borrow().get(&h).cloned())
}

/// Takes them all at once and goes on when they are ready, or after a moment if some program does not answer.
pub fn shoot_all(list: Vec<isize>, size: (f32, f32), then: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || {
        let (tx, rx) = std::sync::mpsc::channel();
        let n = list.len();
        for h in list {
            let tx = tx.clone();
            std::thread::spawn(move || {
                let p = unsafe { !windows::Win32::UI::WindowsAndMessaging::IsHungAppWindow(HWND(h as _)).as_bool() }.then(|| shoot(HWND(h as _), (size.0 / 2.0, size.1 / 2.0))).flatten();
                post(move || {
                    if let Some(i) = p.and_then(|p| Image::from_pixels(&crate::gpu(), &p).ok()) {
                        SHOTS.with(|s| s.borrow_mut().insert(h, i));
                        crate::desktop::redraw_cover();
                        popup::redraw("switch");
                    }
                });
                let _ = tx.send(());
            });
        }
        let end = std::time::Instant::now() + std::time::Duration::from_millis(450);
        for _ in 0..n {
            if rx.recv_timeout(end.saturating_duration_since(std::time::Instant::now())).is_err() {
                break;
            }
        }
        post(then);
    });
}

/// The part `r` of the screen of a window, even if others cover it.
pub fn window(h: HWND, r: Rect) -> Option<Pixels> {
    draw(h, r, 1.0)
}

fn draw(h: HWND, r: Rect, k: f32) -> Option<Pixels> {
    unsafe {
        let mut all = RECT::default();
        windows::Win32::UI::WindowsAndMessaging::GetWindowRect(h, &mut all).ok()?;
        let (w, hh) = (all.right - all.left, all.bottom - all.top);
        if !(1..=8000).contains(&w) || !(1..=8000).contains(&hh) {
            return None;
        }
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let b = CreateCompatibleBitmap(screen, w, hh);
        let old = SelectObject(dc, b.into());
        // 2 = also what the GPU draws.
        let ok = PrintWindow(h, dc, PRINT_WINDOW_FLAGS(2)).as_bool();
        // Without the invisible border, and shrunk by Windows, softly, before reading it.
        let (sw, sh) = ((r.w * k) as i32, (r.h * k) as i32);
        let small = CreateCompatibleDC(Some(screen));
        let sb = CreateCompatibleBitmap(screen, sw, sh);
        let old2 = SelectObject(small, sb.into());
        SetStretchBltMode(small, HALFTONE);
        let _ = StretchBlt(small, 0, 0, sw, sh, Some(dc), r.x as i32 - all.left, r.y as i32 - all.top, r.w as i32, r.h as i32, SRCCOPY);
        SelectObject(small, old2);
        SelectObject(dc, old);
        let p = ok.then(|| crate::apps::pixels(sb)).flatten().map(|mut p| {
            p.data.as_chunks_mut::<4>().0.iter_mut().for_each(|q| q[3] = 255);
            p
        });
        let _ = DeleteObject(sb.into());
        let _ = DeleteObject(b.into());
        let _ = DeleteDC(small);
        let _ = DeleteDC(dc);
        ReleaseDC(None, screen);
        p
    }
}

impl Panel for Previews {
    fn size(&mut self, _: &mut Ui) -> (f32, f32) {
        let n = self.item.windows.len().max(1);
        if n > 5 {
            return (300.0, n.min(14) as f32 * 34.0 + 12.0);
        }
        (n as f32 * (PICTURE.0 + 16.0) + 8.0, HEAD + PICTURE.1 + 16.0)
    }

    fn paint(&mut self, ui: &mut Ui, r: Rect, skin: &Skin) {
        if !self.asked {
            self.asked = true;
            let hs: Vec<isize> = self.item.windows.iter().filter(|w| !w.minimized && w.hwnd > 0).map(|w| w.hwnd).collect();
            if hs.len() <= 5 && !hs.is_empty() {
                std::thread::spawn(move || {
                    for h in hs {
                        if let Some(p) = shoot(HWND(h as _), PICTURE) {
                            post(move || {
                                if let Ok(i) = Image::from_pixels(&crate::gpu(), &p) {
                                    SHOTS.with(|s| s.borrow_mut().insert(h, i));
                                }
                                popup::redraw_all();
                            });
                        }
                    }
                });
            }
        }
        // Closed ones go away while it is open.
        if let Some(now) = tasks::items().into_iter().find(|i| i.key == self.item.key) {
            self.item.windows = now.windows;
        }
        let ink = skin.ink(&mut ui.c, r, 16.0);
        let list = self.item.windows.len() > 5;
        for (i, w) in self.item.windows.clone().into_iter().enumerate() {
            let c = if list { rect(r.x + 6.0, r.y + 6.0 + i as f32 * 34.0, r.w - 12.0, 34.0) } else { rect(r.x + 8.0 + i as f32 * (PICTURE.0 + 16.0), r.y + 4.0, PICTURE.0 + 8.0, r.h - 8.0) };
            let id = ui::id(("win", w.hwnd));
            let (a, h, _) = ui.pressable(id, c);
            ui.hand = false;
            ui.c.fill(c, 11.0, ink.text.fade(0.10 * h));
            let head = rect(c.x + 8.0, c.y, c.w - 12.0, HEAD);
            let head = if list { Rect { h: c.h, ..head } } else { head };
            if let Some(img) = crate::apps::icon(&self.item.icon) {
                ui.c.image(&img, rect(head.x, head.cy() - 8.0, 16.0, 16.0), 1.0);
            }
            let x = rect(head.right() - 26.0, head.cy() - 12.0, 24.0, 24.0);
            ui.c.text(&w.title, rect(head.x + 24.0, head.y, x.x - head.x - 28.0, head.h), &Font::ui(12.0), ink.text, Align::Left, VAlign::Middle);
            if !list {
                let pic = rect(c.x + 4.0, c.y + HEAD, PICTURE.0, PICTURE.1);
                match SHOTS.with(|s| s.borrow().get(&w.hwnd).cloned()) {
                    Some(s) => {
                        let f = pic.fit(s.w, s.h);
                        ui.c.shadow(f, 7.0, 6.0, 1.5, Color::BLACK.a(0.3));
                        ui.c.cover(&s, f, 7.0, 1.0);
                    }
                    None => {
                        ui.c.fill(pic, 7.0, ink.fill());
                        if let Some(img) = crate::apps::icon(&self.item.icon) {
                            ui.c.image(&img, pic.center(40.0, 40.0), 0.9);
                        }
                    }
                }
            }
            let cl = ui.area(ui::id((id, "x")), x);
            let ch = ui.on(ui::id((id, "xh")), cl.hover);
            ui.c.fill(x, 7.0, Color::hex(0xE5484D).fade(ch));
            ui.c.icon("\u{E8BB}", x, 9.5, ink.text.fade(0.65).mix(Color::WHITE, ch));
            let hwnd = w.hwnd;
            if cl.clicked || a.middle {
                tasks::close(hwnd);
                if self.item.windows.len() <= 1 {
                    window::timer(0, false, || popup::close("windows"));
                }
            } else if a.clicked {
                window::timer(0, false, move || {
                    popup::close("windows");
                    tasks::activate(hwnd);
                });
            }
        }
        // Gone when the pointer leaves.
        if ui.mouse.is_none() && ui.time > 0.0 && !has_mouse() {
            ui.after(0.25);
        }
    }
}
