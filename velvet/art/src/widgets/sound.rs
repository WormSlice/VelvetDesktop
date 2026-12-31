//! Music: what is playing, and what it sounds like.
use super::{Act, Cx};
use velvet_gfx::canvas::Paint;
use velvet_gfx::{Align, Color, Font, Image, Rect, VAlign, rect, ui};

const DISPLAY: &str = "Segoe UI Variable Display";

/// The colour of the song, or the one the person chose.
fn tint(x: &Cx) -> Color {
    if x.opt("accent").is_empty() { x.d.music.accent.unwrap_or(x.accent) } else { x.accent }
}

fn names(x: &Cx) -> (String, String) {
    let m = &x.d.music;
    if m.active { (m.title.clone(), m.artist.clone()) } else { ("Sin música".into(), "Pon una canción y aparecerá aquí".into()) }
}

fn time(s: f64) -> String {
    let s = s.max(0.0) as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

/// The cover, or an abstract one with the colours of the widget.
fn sleeve(x: &mut Cx, r: Rect, radius: f32) {
    let c = tint(x);
    match x.d.music.cover.clone() {
        Some(i) => x.ui.c.cover(&i, r, radius, 1.0),
        None => blank(&x.ui.c, r, radius, c),
    }
}

fn blank(c: &velvet_gfx::Canvas, r: Rect, radius: f32, tint: Color) {
    c.fill(r, radius, Paint::diagonal(r, tint.mix(Color::WHITE, 0.25), tint.mix(Color::BLACK, 0.55)));
    c.layer_round(r, radius, 1.0);
    for i in 0..5 {
        let k = r.w * (0.95 - i as f32 * 0.17);
        c.ring(r.x + r.w * 0.86, r.bottom() - r.h * 0.10, k, r.w * 0.018, Color::WHITE.a(0.10 + 0.05 * i as f32));
    }
    c.unlayer();
}

/// Shadow only for the letters of a widget that also has things without it.
fn letters(x: &mut Cx, f: impl FnOnce(&mut Cx)) {
    x.ui.c.shadow_begin();
    f(x);
    let halo = if x.ink.luma() > 0.5 { Color::BLACK.a(0.5) } else { Color::WHITE.a(0.6) };
    x.ui.c.shadow_end(6.0, 1.5, halo);
}

/// Previous, play and next, seen while the pointer is over.
fn controls(x: &mut Cx, cx: f32, cy: f32, k: f32, ink: Color, size: f32) {
    for (i, (g, act)) in [("\u{F8AC}", Act::Previous), (if x.d.music.playing { "\u{F8AE}" } else { "\u{F5B0}" }, Act::PlayPause), ("\u{F8AD}", Act::Next)].into_iter().enumerate() {
        let r = rect(cx + (i as f32 - 1.0) * size * 2.2 - size, cy - size, size * 2.0, size * 2.0);
        let a = x.area(g, r);
        let h = x.ui.on(ui::id(("ctl", i)), a.hover);
        let s = size * (if i == 1 { 1.25 } else { 0.95 }) * (1.0 + 0.12 * h);
        x.ui.c.icon(g, r, s, ink.fade(k * (0.82 + 0.18 * h)));
        if a.clicked && k > 0.3 {
            x.acts.push(act);
        }
    }
}

pub fn vinyl(x: &mut Cx) {
    let (cx, cy, r) = (142.0, 138.0, 124.0);
    let turn = if x.d.music.playing { (x.d.time * 200.0 % 360.0) as f32 } else { x.ui.spring_value(ui::id("turn")).unwrap_or(0.0) };
    // Kept, so it stays where it was when the music stops.
    x.ui.keep(ui::id("turn"), turn);
    let c = tint(x);
    x.ui.c.shadow(rect(cx - r, cy - r, r * 2.0, r * 2.0), r, 26.0, 10.0, Color::BLACK.a(0.42));
    x.ui.c.circle(cx, cy, r, Color::hex(0x101114));
    for i in 0..17 {
        x.ui.c.ring(cx, cy, 53.0 + i as f32 * 4.1, 0.9, Color::WHITE.a(if i % 5 == 4 { 0.02 } else { 0.075 }));
    }
    // Two reflections that stay still while the record turns: wedges one over another.
    for (a, k) in [(-38.0f32, 0.028), (142.0, 0.02)] {
        for i in 1..=9 {
            let at = |d: f32| {
                let t = (a + d).to_radians();
                (cx + t.cos() * (r - 1.0), cy + t.sin() * (r - 1.0))
            };
            let (p, q) = (at(-2.4 * i as f32), at(2.4 * i as f32));
            x.ui.c.shape(&format!("M{cx} {cy}L{} {}A{r} {r} 0 0 1 {} {}Z", p.0, p.1, q.0, q.1, r = r - 1.0), 0.0, Color::WHITE.a(k));
        }
    }
    x.ui.c.rotate(turn, cx, cy);
    sleeve(x, rect(cx - 46.0, cy - 46.0, 92.0, 92.0), 46.0);
    x.ui.c.pop();
    x.ui.c.ring(cx, cy, 46.0, 1.5, Color::BLACK.a(0.4));
    x.ui.c.circle(cx, cy, 5.0, Color::hex(0xE9E6DF));
    // The arm falls on the record while it plays.
    let on = x.ui.spring(ui::id("arm"), x.d.music.playing as u8 as f32, 0.7, 0.8);
    let (px, py) = (cx + r + 6.0, cy - r + 14.0);
    x.ui.c.rotate(24.0 * on - 6.0, px, py);
    let metal = Paint::across(rect(px - 4.0, py, 8.0, 10.0), Color::hex(0xF3F3F5), Color::hex(0x9DA1AA));
    x.ui.c.curve(&[(px, py), (px, py + 90.0), (px - 8.0, py + 140.0), (px - 20.0, py + 160.0)], 5.0, metal.clone());
    x.ui.c.translate(px - 24.0, py + 164.0);
    x.ui.c.rotate(32.0, 0.0, 0.0);
    x.ui.c.fill(rect(-7.0, -10.0, 14.0, 26.0), 3.0, Color::hex(0x2A2B31));
    x.ui.c.fill(rect(-7.0, 8.0, 14.0, 4.0), 0.0, c);
    x.ui.c.pop();
    x.ui.c.pop();
    x.ui.c.circle(px, py, 13.0, Color::hex(0x2A2B31));
    x.ui.c.circle(px, py, 8.0, metal);
    x.ui.c.pop();
    let a = x.area("disc", rect(cx - r, cy - r, r * 2.0, r * 2.0));
    if a.clicked {
        x.acts.push(Act::PlayPause);
    }
    let (title, artist) = names(x);
    letters(x, |x| {
        let b = rect(316.0, 60.0, x.w - 322.0, 100.0);
        let f = Font::new(DISPLAY, 31.0, 700).wrap().lead(1.12);
        let h = x.ui.c.measure(&title, &f, b.w).1.min(72.0);
        x.ui.c.text(&title, rect(b.x, b.y, b.w, 74.0), &f, x.ink, Align::Left, VAlign::Top);
        x.ui.c.text(&artist, rect(b.x, b.y + h + 6.0, b.w, 26.0), &Font::new(DISPLAY, 18.0, 500), x.ink.fade(0.8), Align::Left, VAlign::Top);
        let m = &x.d.music;
        if m.length > 0.0 {
            let l = rect(b.x, b.y + h + 50.0, b.w - 14.0, 3.0);
            x.ui.c.fill(l, 1.5, x.ink.fade(0.25));
            x.ui.c.fill(rect(l.x, l.y, l.w * (m.position / m.length) as f32, 3.0), 1.5, c.mix(x.ink, 0.15));
        }
        controls(x, b.x + 52.0, b.y + h + 86.0, 1.0, x.ink, 17.0);
    });
    x.after(if x.d.music.playing { 1.0 / 30.0 } else { 600.0 });
}

pub fn cover(x: &mut Cx) {
    let all = x.area("all", x.all());
    let h = x.ui.on(ui::id("over"), all.hover);
    let c = tint(x);
    let r = rect(30.0, 26.0, 260.0, 260.0);
    let on = x.ui.spring(ui::id("play"), x.d.music.playing as u8 as f32, 0.5, 0.85);
    x.ui.c.rotate(-3.0 * (1.0 - h), r.cx(), r.cy());
    x.ui.c.zoom(0.94 + 0.06 * on, r.cx(), r.cy());
    // Light of its own colour under it.
    x.ui.c.shadow(r.inset(8.0), 20.0, 40.0, 22.0, c.mix(Color::BLACK, 0.25).a(0.62));
    sleeve(x, r, 14.0);
    x.ui.c.stroke(r, 14.0, 1.0, Color::WHITE.a(0.16));
    x.ui.c.fill(r, 14.0, Color::BLACK.a(0.38 * h));
    controls(x, r.cx(), r.cy(), h, Color::WHITE, 26.0);
    x.ui.c.pop();
    x.ui.c.pop();
    let (t, a) = names(x);
    letters(x, |x| {
        x.ui.c.text(&t, rect(14.0, 312.0, x.w - 28.0, 34.0), &Font::new(DISPLAY, 24.0, 700), x.ink, Align::Center, VAlign::Middle);
        x.ui.c.text(&a, rect(14.0, 344.0, x.w - 28.0, 26.0), &Font::new(DISPLAY, 16.0, 500), x.ink.fade(0.78), Align::Center, VAlign::Middle);
    });
    x.after(600.0);
}

/// The name of the song is its own progress bar.
pub fn title(x: &mut Cx) {
    let (t, a) = names(x);
    let f = x.face(Font::new(DISPLAY, 66.0, 800).track(-20.0).lead(1.04)).wrap();
    let w = x.w - 16.0;
    let mut f = f;
    while x.ui.c.measure(&t, &f, w).1 > f.size * 2.3 && f.size > 26.0 {
        f = f.size(f.size - 4.0);
    }
    let h = x.ui.c.measure(&t, &f, w).1;
    let r = rect(8.0, 46.0, w, h + 4.0);
    x.text(&a, 10.0, 8.0, &Font::new(DISPLAY, 22.0, 600), x.accent, Align::Left);
    let m = &x.d.music;
    let k = if m.length > 0.0 { (m.position / m.length) as f32 } else { 1.0 };
    x.ui.c.text(&t, r, &f, x.ink.fade(0.38), Align::Left, VAlign::Top);
    // Line by line: the played part shines.
    let lines = (h / (f.size * 1.04)).round().max(1.0);
    let real = if lines < 1.5 { x.ui.c.measure(&t, &f, 1e4).0 } else { w };
    for i in 0..lines as usize {
        let part = (k * lines - i as f32).clamp(0.0, 1.0);
        x.ui.c.clip(rect(r.x - 4.0, r.y + i as f32 * f.size * 1.04, 4.0 + real * part, f.size * 1.04 + if i as f32 + 1.0 == lines { 20.0 } else { 0.0 }));
        x.ui.c.text(&t, r, &f, x.ink, Align::Left, VAlign::Top);
        x.ui.c.unclip();
    }
    if m.length > 0.0 {
        let s = format!("{}   {}", time(m.position), time(m.length));
        x.text(&s, 10.0, r.bottom() + 8.0, &Font::new(DISPLAY, 16.0, 500), x.ink.fade(0.75), Align::Left);
    }
    let area = x.area("t", x.all());
    if area.clicked {
        x.acts.push(Act::PlayPause);
    }
    x.after(if x.d.music.playing { 0.5 } else { 600.0 });
}

pub fn cassette(x: &mut Cx) {
    let r = rect(14.0, 12.0, 352.0, 222.0);
    let c = tint(x);
    let shell = Color::hex(0x23252B);
    x.ui.c.shadow(r, 16.0, 28.0, 12.0, Color::BLACK.a(0.45));
    x.ui.c.fill(r, 16.0, Paint::down(r, shell.mix(Color::WHITE, 0.10), shell.mix(Color::BLACK, 0.25)));
    x.ui.c.stroke(r.inset(1.0), 15.0, 1.2, Color::WHITE.a(0.14));
    for (px, py) in [(13.0, 13.0), (339.0, 13.0), (13.0, 209.0), (339.0, 209.0)] {
        x.ui.c.circle(r.x + px, r.y + py, 4.2, Color::BLACK.a(0.55));
        x.ui.c.line(r.x + px - 2.0, r.y + py - 2.0, r.x + px + 2.0, r.y + py + 2.0, 1.1, Color::WHITE.a(0.4));
    }
    // The label: paper with three stripes.
    let l = rect(r.x + 24.0, r.y + 22.0, r.w - 48.0, 146.0);
    x.ui.c.fill(l, 9.0, Color::hex(0xF3EBDC));
    x.ui.c.layer_round(l, 9.0, 1.0);
    for (i, k) in [0.0, 0.28, 0.52].into_iter().enumerate() {
        x.ui.c.fill(rect(l.x, l.y + 104.0 + i as f32 * 14.0, l.w, 14.0), 0.0, c.mix(Color::hex(0xF3EBDC), k));
    }
    x.ui.c.unlayer();
    let (t, a) = names(x);
    let line = Color::hex(0x2B2A33);
    let hand = Font::new("Segoe Print", 20.0, 700);
    x.ui.c.text(&t, rect(l.x + 16.0, l.y + 3.0, l.w - 32.0, 30.0), &hand, line, Align::Left, VAlign::Middle);
    x.ui.c.fill(rect(l.x + 16.0, l.y + 32.0, l.w - 32.0, 1.0), 0.0, line.a(0.35));
    x.ui.c.text(&a, rect(l.x + 16.0, l.y + 32.0, l.w - 32.0, 22.0), &hand.size(13.0), line.a(0.75), Align::Left, VAlign::Middle);
    // Window and reels: the tape goes from one to the other as the song goes on.
    let w = rect(l.x + 52.0, l.y + 60.0, l.w - 104.0, 56.0);
    x.ui.c.fill(w, 28.0, Color::hex(0x17181C));
    let m = &x.d.music;
    let done = if m.length > 0.0 { (m.position / m.length) as f32 } else { 0.4 };
    let turn = if m.playing { (x.d.time * 110.0 % 360.0) as f32 } else { x.ui.spring_value(ui::id("turn")).unwrap_or(0.0) };
    x.ui.keep(ui::id("turn"), turn);
    x.ui.c.layer_round(w.inset(2.0), 26.0, 1.0);
    for (i, k) in [1.0 - done, done].into_iter().enumerate() {
        let (cx, cy) = (if i == 0 { w.x + 32.0 } else { w.right() - 32.0 }, w.cy());
        x.ui.c.circle(cx, cy, 20.0 + 34.0 * k, Color::hex(0x4A342B));
        x.ui.c.ring(cx, cy, 18.0 + 28.0 * k, 1.0, Color::WHITE.a(0.07));
        x.ui.c.circle(cx, cy, 17.0, Color::hex(0xF1EEE7));
        x.ui.c.rotate(turn, cx, cy);
        x.ui.c.circle(cx, cy, 10.5, Color::hex(0x17181C));
        for n in 0..6 {
            let a = n as f32 / 6.0 * std::f32::consts::TAU;
            x.ui.c.line(cx + a.cos() * 11.5, cy + a.sin() * 11.5, cx + a.cos() * 7.0, cy + a.sin() * 7.0, 3.2, Color::hex(0xF1EEE7));
        }
        x.ui.c.pop();
    }
    x.ui.c.unlayer();
    // Foot of the case.
    let f = format!("M{} {}L{} {}L{} {}L{} {}Z", r.x + 62.0, r.bottom(), r.x + 76.0, r.bottom() - 40.0, r.right() - 76.0, r.bottom() - 40.0, r.right() - 62.0, r.bottom());
    x.ui.c.shape(&f, 0.0, Color::BLACK.a(0.28));
    for px in [96.0, 132.0, 220.0, 256.0] {
        x.ui.c.circle(r.x + px, r.bottom() - 16.0, 6.0, Color::BLACK.a(0.6));
    }
    if x.area("all", r).clicked {
        x.acts.push(Act::PlayPause);
    }
    x.after(if x.d.music.playing { 1.0 / 24.0 } else { 600.0 });
}

/// Every new sound brings a new picture; between them there is nothing to do.
fn beat(x: &mut Cx) {
    x.after(600.0);
}

pub fn bars(x: &mut Cx) {
    let n = x.d.bands.len().max(1);
    let step = x.w / n as f32;
    let base = x.h * 0.74;
    let across = |a: f32| Paint::Linear((0.0, 0.0), (x.w, 0.0), vec![(0.0, x.accent.fade(a)), (0.5, x.accent.mix(x.ink, 0.45).fade(a)), (1.0, x.ink.fade(a))]);
    for (i, b) in x.d.bands.iter().enumerate() {
        let h = (b * base * 0.96).max(3.0);
        let px = i as f32 * step + step * 0.2;
        let w = step * 0.6;
        x.ui.c.fill(rect(px, base - h, w, h), w / 2.0, across(1.0));
        // Their reflection, shorter and faint.
        x.ui.c.fill(rect(px, base + 5.0, w, h * 0.28), w / 2.0, across(0.22));
    }
    beat(x);
}

pub fn wave(x: &mut Cx) {
    let b = &x.d.bands;
    let cy = x.h / 2.0;
    let t = x.d.time as f32;
    for (layer, (k, speed, w)) in [(0.45, 0.9, 1.6), (0.7, -0.7, 2.2), (1.0, 0.5, 3.4)].into_iter().enumerate() {
        let mut pts = vec![];
        for i in 0..=48 {
            let u = i as f32 / 48.0;
            let env = (u * std::f32::consts::PI).sin().max(0.0).powf(1.4);
            let band = b.get(((u - 0.5).abs() * 2.0 * b.len() as f32 * 0.6) as usize).copied().unwrap_or(0.0);
            let y = (u * 17.0 + t * speed * 3.0 + layer as f32).sin() * 0.6 + (u * 29.0 - t * speed * 2.2).sin() * 0.4;
            pts.push((u * x.w, cy + y * env * (2.0 + band * x.h * 0.52 * k)));
        }
        let c = x.accent.mix(x.ink, layer as f32 * 0.42);
        let p = Paint::Linear((0.0, 0.0), (x.w, 0.0), vec![(0.0, c.a(0.0)), (0.2, c.fade(0.35 + 0.65 * k)), (0.8, c.fade(0.35 + 0.65 * k)), (1.0, c.a(0.0))]);
        x.ui.c.curve(&pts, w, p);
    }
    beat(x);
}

pub fn ring(x: &mut Cx) {
    let (cx, cy) = (x.w / 2.0, x.h / 2.0);
    let c = tint(x);
    let n = 96;
    let b = &x.d.bands;
    let bass = b.iter().take(6).sum::<f32>() / 6.0;
    let r = 104.0 + bass * 6.0;
    for i in 0..n {
        // Same on both sides, with the bass at the bottom.
        let u = (i as f32 / n as f32 - 0.5).abs() * 2.0;
        let v = b.get((u * b.len() as f32 * 0.72) as usize).copied().unwrap_or(0.0);
        let a = (i as f32 / n as f32 * 360.0 - 90.0 + 180.0 + 180.0 / n as f32).to_radians();
        let len = 4.0 + v * 62.0;
        x.ui.c.line(cx + a.cos() * r, cy + a.sin() * r, cx + a.cos() * (r + len), cy + a.sin() * (r + len), 3.4, c.mix(x.ink, 0.25 + 0.6 * v));
    }
    let k = 92.0 + bass * 5.0;
    x.ui.c.shadow(rect(cx - k, cy - k, k * 2.0, k * 2.0), k, 22.0, 6.0, Color::BLACK.a(0.35));
    let img: Option<Image> = x.d.music.cover.clone();
    let b = rect(cx - k, cy - k, k * 2.0, k * 2.0);
    match img {
        Some(i) => x.ui.c.cover(&i, b, k, 1.0),
        None => {
            blank(&x.ui.c, b, k, c);
        }
    }
    if x.area("play", b).clicked {
        x.acts.push(Act::PlayPause);
    }
    beat(x);
}
