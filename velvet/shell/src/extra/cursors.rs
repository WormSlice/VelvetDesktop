//! Pointers drawn here. Windows forgets them when asked to load the person's own again.
use super::*;
use velvet_gfx::{Canvas, Color, image};
use windows::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};

thread_local! {
    /// What is on now: design, colour and size.
    static NOW: RefCell<Option<(String, String, u32)>> = const { RefCell::new(None) };
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Arrow,
    Hand,
    Text,
    Cross,
    /// Turned that many degrees from up and down.
    Resize(i32),
    Move,
    No,
}

/// Which of Windows' pointers each one replaces, and its point of 32.
const ALL: [(Kind, SYSTEM_CURSOR_ID, (f32, f32)); 10] = [
    (Kind::Arrow, OCR_NORMAL, (5.0, 3.0)),
    (Kind::Hand, OCR_HAND, (12.0, 2.0)),
    (Kind::Text, OCR_IBEAM, (16.0, 16.0)),
    (Kind::Cross, OCR_CROSS, (16.0, 16.0)),
    (Kind::Resize(0), OCR_SIZENS, (16.0, 16.0)),
    (Kind::Resize(90), OCR_SIZEWE, (16.0, 16.0)),
    (Kind::Resize(-45), OCR_SIZENWSE, (16.0, 16.0)),
    (Kind::Resize(45), OCR_SIZENESW, (16.0, 16.0)),
    (Kind::Move, OCR_SIZEALL, (16.0, 16.0)),
    (Kind::No, OCR_NO, (16.0, 16.0)),
];

fn colors(theme: &str) -> (Color, Color) {
    match theme {
        "Nieve" => (Color::hex(0xFBFBF8), Color::hex(0x2B2D33)),
        "Acento" => {
            let a = crate::skin::accent();
            (a, a.ink())
        }
        _ => (Color::hex(0x16171B), Color::hex(0xFFFFFF)),
    }
}

/// Draws one in a box of 32 by 32: first all of it thicker, as its border, then inside.
fn draw(c: &mut Canvas, kind: Kind, theme: &str) {
    let (inside, border) = colors(theme);
    let dot = theme == "Punto";
    for (color, more) in [(border, 1.5), (inside, 0.0)] {
        match kind {
            Kind::Arrow if dot => c.circle(8.0, 8.0, 5.5 + more, color),
            Kind::Hand if dot => {
                c.ring(12.0, 9.0, 8.0, 3.0 + more * 2.0, color);
                c.circle(12.0, 9.0, 2.0 + more * 0.6, color);
            }
            Kind::Arrow => {
                // Short tail and round corners: the stroke rounds them.
                let d = "M6 4.5V24.2L11.3 19.4L14.6 27L18.4 25.3L15.1 17.9H22.2Z";
                c.shape(d, 2.0 + more * 2.0, color);
                c.shape(d, 0.0, color);
            }
            Kind::Hand => {
                let b = |x: f32, y: f32, w: f32, h: f32| rect(x, y, w, h).inset(-more);
                c.fill(b(10.0, 3.0, 4.4, 18.0), 2.2 + more, color);
                for (x, y) in [(14.6, 10.6), (18.6, 11.4), (22.6, 12.6)] {
                    c.fill(b(x, y, 3.8, 10.0), 1.9 + more, color);
                }
                c.fill(b(10.0, 15.0, 16.4, 13.0), 6.0 + more, color);
                c.rotate(-38.0, 8.0, 19.0);
                c.fill(b(5.9, 13.4, 4.2, 11.0), 2.1 + more, color);
                c.pop();
            }
            Kind::Text => {
                let w = 2.0 + more * 2.0;
                c.line(16.0, 7.0, 16.0, 25.0, w, color);
                c.line(12.6, 6.0, 19.4, 6.0, w, color);
                c.line(12.6, 26.0, 19.4, 26.0, w, color);
            }
            Kind::Cross => {
                c.line(16.0, 5.0, 16.0, 27.0, 1.6 + more * 2.0, color);
                c.line(5.0, 16.0, 27.0, 16.0, 1.6 + more * 2.0, color);
            }
            Kind::Resize(_) | Kind::Move => {
                let turns: &[f32] = if let Kind::Resize(d) = kind { &[d as f32] } else { &[0.0, 90.0] };
                for t in turns {
                    c.rotate(*t, 16.0, 16.0);
                    c.line(16.0, 7.0, 16.0, 25.0, 2.2 + more * 2.0, color);
                    for d in ["M16 3.6L20.4 9H11.6Z", "M16 28.4L20.4 23H11.6Z"] {
                        c.shape(d, 1.0 + more * 2.0, color);
                        c.shape(d, 0.0, color);
                    }
                    c.pop();
                }
            }
            Kind::No => {
                c.ring(16.0, 16.0, 9.0, 3.0 + more * 2.0, color);
                c.line(10.0, 10.0, 22.0, 22.0, 3.0 + more * 2.0, color);
            }
        }
    }
}

fn make(kind: Kind, theme: &str, size: f32, hot: (f32, f32)) -> Option<HICON> {
    let gpu = crate::gpu();
    let k = size / 32.0;
    let img = Canvas::offscreen(&gpu, 32.0, 32.0, k, Color::CLEAR, |c| draw(c, kind, theme)).ok()?;
    let mut p = image::read(&gpu, &img.tex).ok()?;
    // Windows wants the colours without the transparency already in them.
    for q in p.data.as_chunks_mut::<4>().0 {
        let a = q[3] as u32;
        if a > 0 {
            q[..3].iter_mut().for_each(|v| *v = (*v as u32 * 255 / a).min(255) as u8);
        }
    }
    unsafe {
        let (w, h) = (p.w as i32, p.h as i32);
        let color = CreateBitmap(w, h, 1, 32, Some(p.data.as_ptr() as _));
        let none = vec![0u8; ((w as usize).div_ceil(16) * 2) * h as usize];
        let mask = CreateBitmap(w, h, 1, 1, Some(none.as_ptr() as _));
        let i = ICONINFO { fIcon: false.into(), xHotspot: (hot.0 * k) as u32, yHotspot: (hot.1 * k) as u32, hbmMask: mask, hbmColor: color };
        let c = CreateIconIndirect(&i).ok();
        let _ = DeleteObject(color.into());
        let _ = DeleteObject(mask.into());
        c
    }
}

pub fn apply(m: Option<&Mod>) {
    let Some(m) = m else {
        if NOW.with(|n| n.borrow().is_some()) {
            give_back();
        }
        return;
    };
    let scale = monitors::all().iter().find(|m| m.primary).map_or(1.0, |m| m.scale);
    let size = 32.0 * scale * if m.panel_size > 0 { m.panel_size as f32 / 100.0 } else { 1.0 };
    let want = (m.theme().to_owned(), crate::skin::accent().to_hex(), size as u32);
    if NOW.with(|n| n.borrow().as_ref() == Some(&want)) {
        return;
    }
    give_back();
    for (kind, id, hot) in ALL {
        let hot = if want.0 == "Punto" && kind == Kind::Arrow { (8.0, 8.0) } else if want.0 == "Punto" && kind == Kind::Hand { (12.0, 9.0) } else { hot };
        if let Some(c) = make(kind, &want.0, size, hot) {
            // It becomes Windows': nothing to free.
            if let Err(e) = unsafe { SetSystemCursor(HCURSOR(c.0), id) } {
                crate::log(&format!("cursores: {e}"));
            }
        }
    }
    NOW.with(|n| *n.borrow_mut() = Some(want));
}

/// The person's own again, from their settings.
pub fn give_back() {
    NOW.with(|n| n.borrow_mut().take());
    unsafe {
        let _ = SystemParametersInfoW(SPI_SETCURSORS, 0, None, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
    }
}

pub fn sample(ui: &mut Ui, m: &Mod) {
    let b = ui.c.bounds();
    let shown = [Kind::Arrow, Kind::Hand, Kind::Text, Kind::Resize(-45), Kind::Move];
    let w = (b.w / shown.len() as f32).min(112.0);
    let k = w / 32.0 * 0.62 * if m.panel_size > 0 { m.panel_size as f32 / 130.0 } else { 0.9 };
    for (i, kind) in shown.into_iter().enumerate() {
        let (x, y) = (b.cx() + (i as f32 - 2.0) * w, b.cy());
        ui.c.translate(x - 16.0, y - 16.0);
        ui.c.zoom(k, 16.0, 16.0);
        draw(&mut ui.c, kind, m.theme());
        ui.c.pop();
        ui.c.pop();
    }
}
