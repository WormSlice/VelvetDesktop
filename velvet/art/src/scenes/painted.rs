//! Scenes painted with the canvas: a tree for the night of cherry blossoms, a pixel-art walk and the two music ones.
use crate::Data;
use velvet_gfx::canvas::Paint;
use velvet_gfx::{Align, Canvas, Color, Font, Rect, VAlign, rect};

/// Small repeatable random numbers.
struct Rnd(u32);
impl Rnd {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32
    }
    fn span(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
}

// ---------- Sakura ----------

fn branch(c: &Canvas, r: &mut Rnd, tips: &mut Vec<(f32, f32)>, x: f32, y: f32, angle: f32, len: f32, width: f32, depth: u32) {
    let steps = 5;
    let (mut px, mut py, mut a) = (x, y, angle);
    let bend = r.span(-0.10, 0.10) - 0.018 * depth as f32;
    for i in 0..steps {
        let l = len / steps as f32;
        a += bend + r.span(-0.09, 0.09);
        let (nx, ny) = (px + a.cos() * l, py - a.sin() * l);
        let w = width * (1.0 - 0.45 * i as f32 / steps as f32);
        c.line(px, py, nx, ny, w, Color::hex(0x1C1226));
        c.line(px - w * 0.2, py - w * 0.28, nx - w * 0.2, ny - w * 0.28, w * 0.25, Color::hex(0x6B4A66).a(0.55));
        if depth <= 1 || (depth == 2 && i > 2) {
            tips.push((nx, ny));
        }
        (px, py) = (nx, ny);
    }
    if depth == 0 {
        return;
    }
    let kids = if depth > 4 { 3 } else { 2 + (r.next() > 0.45) as u32 };
    for k in 0..kids {
        let spread = r.span(0.28, 0.72) * if k % 2 == 0 { 1.0 } else { -1.0 };
        let l = len * r.span(0.66, 0.84);
        branch(c, r, tips, px, py, a + spread, l, width * 0.6, depth - 1);
    }
}

pub fn sakura(c: &mut Canvas) {
    let mut r = Rnd(90210);
    let mut tips = vec![];
    branch(c, &mut r, &mut tips, -60.0, 1130.0, 1.12, 400.0, 84.0, 5);
    branch(c, &mut r, &mut tips, -40.0, 560.0, 0.30, 300.0, 36.0, 4);
    // A bough that comes in from the top.
    branch(c, &mut r, &mut tips, 420.0, -60.0, -0.55, 280.0, 22.0, 4);
    // Blossom in three coats: shade, body and light.
    for (shift, lo, hi, size, n) in [
        ((7.0, 12.0), 0x7E3F73, 0xA95A8C, 17.0, 2),
        ((0.0, 0.0), 0xD9709F, 0xF29ABF, 14.0, 4),
        ((-5.0, -8.0), 0xFBC0D6, 0xFFEAF2, 9.0, 4),
    ] {
        for t in &tips {
            for _ in 0..n {
                let (d, a) = (r.next().sqrt() * 34.0, r.span(0.0, 6.283));
                let (x, y) = (t.0 + shift.0 + a.cos() * d, t.1 + shift.1 + a.sin() * d * 0.8);
                let col = Color::hex(lo).mix(Color::hex(hi), r.next());
                let k = size * r.span(0.45, 1.0);
                // Five petals read as a flower, a disc reads as a dot.
                if size < 15.0 && k > 6.0 {
                    let turn = r.span(0.0, 6.283);
                    for p in 0..5 {
                        let q = turn + p as f32 * 1.2566;
                        c.circle(x + q.cos() * k * 0.52, y + q.sin() * k * 0.52, k * 0.44, col);
                    }
                    c.circle(x, y, k * 0.2, Color::hex(0xC94F7C));
                } else {
                    c.circle(x, y, k * 0.7, col.a(0.92));
                }
            }
        }
    }
}

// ---------- Pixel adventure (320x180) ----------

const HERO: [[&str; 14]; 2] = [
    [
        "...hhhhh....", "..hhhhhhh...", "..hsshsss...", "..hssksks...", "...ssssss...", "...rrrrr....", "..rcccccr...",
        "..rcccccr...", "..scccccs...", "...bbbbb....", "...bb.bb....", "..bb...bb...", "..oo...oo...", "............",
    ],
    [
        "...hhhhh....", "..hhhhhhh...", "..hsshsss...", "..hssksks...", "...ssssss...", "...rrrrr....", "...rcccr....",
        "...rcccs....", "...scccc....", "...bbbbb....", "....bbb.....", "....bbb.....", "....ooo.....", "............",
    ],
];
const SLIME: [&str; 7] = ["....gggg....", "..gglllggg..", ".gglkglkggg.", ".ggggggggggg", "gggggggggggg", "gggggggggggg", ".dddddddddd."];
const TREE: [&str; 13] = [
    "......t......", ".....tt......", ".....tuu.....", "....ttuu.....", "....tttuu....", "...ttuuuu....", "..tttuu.uu...", "....tttuu....",
    "...tttuuuu...", "..ttttuuuuu..", ".tttttuuuuuu.", "......ww.....", "......ww.....",
];

fn ink(ch: u8) -> Option<Color> {
    Some(Color::hex(match ch {
        b'h' => 0x5B3A29,
        b's' => 0xF2C29B,
        b'k' => 0x23182B,
        b'r' => 0xD8433B,
        b'c' => 0x3D6FD1,
        b'b' => 0x2B3A67,
        b'o' => 0x4A2E22,
        b'g' => 0x57C25B,
        b'l' => 0xA8EE92,
        b'd' => 0x2E7A45,
        b't' => 0x1E6B47,
        b'u' => 0x2F8F56,
        b'w' => 0x6B4430,
        b'y' => 0xFFD84A,
        b'z' => 0xC98A1B,
        _ => return None,
    }))
}

fn sprite(c: &Canvas, rows: &[&str], x: f32, y: f32) {
    for (j, row) in rows.iter().enumerate() {
        let b = row.as_bytes();
        let mut i = 0;
        while i < b.len() {
            let n = b[i..].iter().take_while(|k| **k == b[i]).count();
            if let Some(col) = ink(b[i]) {
                c.fill(rect(x + i as f32, y + j as f32, n as f32, 1.0), 0.0, col);
            }
            i += n;
        }
    }
}

fn hash(n: f32) -> f32 {
    ((n * 127.1).sin() * 43758.547).rem_euclid(1.0)
}

pub fn pixel(c: &mut Canvas, d: &Data) {
    let (w, t) = (c.w.max(320.0), d.time as f32);
    let ground = 152.0;
    for y in 0..38 {
        let k = y as f32 / 37.0;
        c.fill(rect(0.0, y as f32 * 4.0, w, 4.0), 0.0, Color::hex(0x3F8CF0).mix(Color::hex(0xBDE8FF), (k * 9.0).floor() / 9.0));
    }
    let sun = (w * 0.78).floor();
    for (r, col) in [(17.0f32, Color::hex(0xFFF3A8).a(0.35)), (12.0, Color::hex(0xFFE970)), (9.0, Color::hex(0xFFF7C4))] {
        let mut y = -r;
        while y <= r {
            let h = (r * r - y * y).max(0.0).sqrt().round();
            c.fill(rect(sun - h, 28.0 + y, h * 2.0, 1.0), 0.0, col);
            y += 1.0;
        }
    }
    for i in 0..6 {
        let (h, sp) = (hash(i as f32 + 3.0), 1.5 + hash(i as f32) * 2.5);
        let x = ((h * w * 2.0 + i as f32 * 71.0 - t * sp).rem_euclid(w + 80.0) - 60.0).floor();
        let y = (10.0 + hash(i as f32 * 5.0) * 48.0).floor();
        let k = 1.0 + (h * 2.0).floor() * 0.5;
        for (dx, dy, ww, hh, col) in
            [(8.0, 0.0, 14.0, 4.0, 0xFFFFFF), (3.0, 4.0, 26.0, 4.0, 0xFFFFFF), (0.0, 8.0, 34.0, 4.0, 0xFFFFFF), (2.0, 11.0, 30.0, 2.0, 0xD3E8FA)]
        {
            c.fill(rect(x + (dx * k).floor(), y + dy, (ww * k).floor(), hh), 0.0, Color::hex(col));
        }
    }
    // Mountains with snow, then two rows of hills, each at its own speed.
    let mut x = 0.0;
    while x < w {
        let far = |x: f32| 60.0 + 26.0 * ((x * 0.021).sin().abs()) + 12.0 * (x * 0.057 + 1.0).sin().abs();
        let px = x + (t * 2.0).floor();
        let h = far(px).floor();
        let top = ground - h;
        let lit = far(px + 1.0) > far(px - 1.0);
        c.fill(rect(x, top, 1.0, h), 0.0, Color::hex(if lit { 0x7C8FE0 } else { 0x5F72C6 }));
        if h > 82.0 {
            c.fill(rect(x, top, 1.0, ((h - 80.0) * 0.9 + (hash(px) * 3.0)).floor()), 0.0, Color::WHITE);
        }
        for (sp, base, amp, f, col, edge) in [(6.0, 34.0, 12.0, 0.019, 0x57B06B, 0x7CCB7F), (12.0, 16.0, 9.0, 0.031, 0x3D9A55, 0x6CC76C)] {
            let q = x + (t * sp).floor();
            let h = (base + amp * (q * f).sin() + 3.0 * (q * f * 2.7).sin()).floor();
            c.fill(rect(x, ground - h, 1.0, h), 0.0, Color::hex(col));
            c.fill(rect(x, ground - h, 1.0, 2.0), 0.0, Color::hex(edge));
        }
        x += 1.0;
    }
    let sp = 12.0;
    let first = (t * sp / 34.0).floor() as i32;
    for i in first..first + (w / 34.0) as i32 + 3 {
        let q = i as f32 * 34.0 + (hash(i as f32) * 22.0).floor();
        let h = (16.0 + 9.0 * (q * 0.031).sin() + 3.0 * (q * 0.031 * 2.7).sin()).floor();
        if hash(i as f32 * 3.0) > 0.25 {
            sprite(c, &TREE, (q - t * sp).floor() - 6.0, ground - h - 11.0);
        }
    }
    let run = (t * 26.0).floor();
    c.fill(rect(0.0, ground, w, 28.0), 0.0, Color::hex(0x8A5636));
    let mut x = -(run.rem_euclid(16.0));
    let mut n = (run / 16.0).floor();
    while x < w {
        c.fill(rect(x, ground, 16.0, 5.0), 0.0, Color::hex(0x55B84C));
        c.fill(rect(x, ground, 16.0, 1.0), 0.0, Color::hex(0x9BE36B));
        for k in 0..4 {
            c.fill(rect(x + k as f32 * 4.0, ground + 5.0, 2.0, 1.0 + (hash(n + k as f32) * 3.0).floor()), 0.0, Color::hex(0x3F9340));
            let (a, b) = (hash(n * 3.0 + k as f32), hash(n * 7.0 + k as f32));
            c.fill(rect(x + (a * 14.0).floor(), ground + 9.0 + (b * 16.0).floor(), 2.0, 1.0), 0.0, Color::hex(0x6E4128));
        }
        x += 16.0;
        n += 1.0;
    }
    // Coins in arcs and slimes to jump over: the hero jumps by itself.
    let hero = (w * 0.3).floor();
    let mut jump = 0.0f32;
    let block = 150.0;
    let start = (run / block).floor() as i32;
    for b in start - 1..start + (w / block) as i32 + 2 {
        let at = b as f32 * block + 70.0 - run;
        let dist = at + 4.0 - hero;
        if dist.abs() < 34.0 {
            jump = jump.max(1.0 - (dist / 34.0).powi(2));
        }
        let hop = ((t * 5.0 + b as f32).sin().max(0.0) * 3.0).floor();
        sprite(c, &SLIME, at.floor(), ground - 7.0 - hop);
        for k in 0..5 {
            let cx = at - 26.0 + k as f32 * 14.0;
            if cx < hero + 4.0 {
                continue;
            }
            let cy = ground - 30.0 - (1.0 - (k as f32 - 2.0).powi(2) / 4.0) * 16.0;
            let ww = ((t * 4.0 + k as f32 * 0.6).cos().abs() * 5.0).round().max(1.0);
            c.fill(rect((cx - ww / 2.0).floor(), cy.floor(), ww, 7.0), 0.0, Color::hex(0xC98A1B));
            c.fill(rect((cx - ww / 2.0).floor(), cy.floor(), (ww - 1.0).max(1.0), 6.0), 0.0, Color::hex(0xFFD84A));
        }
    }
    let y = ground - 13.0 - (jump * 30.0).floor();
    let frame = if jump > 0.02 { 0 } else { (t * 8.0) as usize % 2 };
    sprite(c, &HERO[frame], hero, y);
}

// ---------- Music ----------

fn glow(c: &Canvas, x: f32, y: f32, r: f32, col: Color, a: f32) {
    c.fill(rect(x - r, y - r, 2.0 * r, 2.0 * r), 0.0, Paint::Radial((x, y), (r, r), vec![(0.0, col.a(a)), (0.45, col.a(a * 0.42)), (1.0, col.a(0.0))]));
}

/// Cover, or a made-up one when the player gives none.
pub fn cover(c: &mut Canvas, d: &Data, r: Rect, radius: f32) {
    if let Some(i) = &d.music.cover {
        return c.cover(i, r, radius, 1.0);
    }
    c.layer_round(r, radius, 1.0);
    c.fill(r, 0.0, Paint::diagonal(r, Color::hex(0xFF6B6B), Color::hex(0x5B2BB5)));
    c.circle(r.x + r.w * 0.66, r.y + r.h * 0.36, r.w * 0.2, Color::hex(0xFFD27A));
    let (x, y, w, h) = (r.x, r.y, r.w, r.h);
    c.shape(
        &format!("M{} {}L{} {}L{} {}L{} {}L{} {}V{}H{}Z", x, y + h * 0.72, x + w * 0.3, y + h * 0.5, x + w * 0.52, y + h * 0.68, x + w * 0.72, y + h * 0.52, x + w, y + h * 0.74, y + h, x),
        0.0,
        Color::hex(0x24124D),
    );
    c.unlayer();
}

pub fn time_text(s: f64) -> String {
    let s = s.max(0.0) as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

const DISPLAY: &str = "Segoe UI Variable Display";

pub fn now_playing(c: &mut Canvas, d: &Data) {
    let (w, h, t) = (c.w, c.h, d.time as f32);
    let a = d.music.accent.unwrap_or(Color::hex(0xE8634F));
    let (hu, s, v) = a.to_hsv();
    let near = |dh: f32, v2: f32| Color::from_hsv((hu + dh).rem_euclid(1.0), (s * 1.05).clamp(0.25, 0.9), v2 * v.max(0.6));
    c.fill(c.bounds(), 0.0, near(0.0, 0.13));
    let bass = d.bands.iter().take(6).sum::<f32>() / 6.0;
    glow(c, w * (0.18 + 0.06 * (t * 0.11).sin()), h * (0.2 + 0.1 * (t * 0.13).cos()), h * 1.05, near(-0.08, 0.95), 0.62);
    glow(c, w * (0.82 + 0.05 * (t * 0.09).cos()), h * (0.16 + 0.08 * (t * 0.12).sin()), h * 0.95, near(0.09, 1.0), 0.5);
    glow(c, w * (0.6 + 0.1 * (t * 0.07).sin()), h * 1.02, h * (0.9 + 0.12 * bass), near(0.02, 0.9), 0.55);
    if !d.music.active {
        c.text("Pon algo de música", c.bounds(), &Font::new(DISPLAY, 64.0, 600), Color::WHITE.a(0.8), Align::Center, VAlign::Middle);
        return;
    }
    let side = 400.0;
    let r = rect(w * 0.5 - 560.0, h / 2.0 - side / 2.0, side, side);
    c.shadow(r, 28.0, 90.0, 30.0, Color::BLACK.a(0.5));
    cover(c, d, r, 28.0);
    let x = r.right() + 70.0;
    let tw = w - x - 120.0;
    c.text(&d.music.title, rect(x, r.y + 30.0, tw, 100.0), &Font::new(DISPLAY, 76.0, 700).track(-20.0), Color::WHITE, Align::Left, VAlign::Middle);
    c.text(&d.music.artist, rect(x, r.y + 134.0, tw, 48.0), &Font::new(DISPLAY, 34.0, 500), Color::WHITE.a(0.82), Align::Left, VAlign::Middle);
    c.text(&d.music.album, rect(x, r.y + 180.0, tw, 36.0), &Font::ui(22.0), Color::WHITE.a(0.55), Align::Left, VAlign::Middle);
    let n = 56;
    for i in 0..n {
        let b = d.bands.get(i * 48 / n).copied().unwrap_or(0.0);
        let bh = 5.0 + b * 92.0;
        c.fill(rect(x + i as f32 * 12.0, r.bottom() - 74.0 - bh / 2.0, 6.0, bh), 3.0, Color::WHITE.a(0.35 + 0.6 * b));
    }
    if d.music.length > 0.0 {
        let k = (d.music.position / d.music.length).clamp(0.0, 1.0) as f32;
        let bar = rect(x, r.bottom() - 8.0, n as f32 * 12.0 - 6.0, 5.0);
        c.fill(bar, 2.5, Color::WHITE.a(0.22));
        c.fill(rect(bar.x, bar.y, bar.w * k, bar.h), 2.5, Color::WHITE);
    }
}

pub fn vinyl(c: &mut Canvas, d: &Data) {
    let (w, h, t) = (c.w, c.h, d.time as f32);
    let a = d.music.accent.unwrap_or(Color::hex(0xD9A441));
    let (hu, s, _) = a.to_hsv();
    let s = s.clamp(0.2, 0.75);
    let all = c.bounds();
    c.fill(all, 0.0, Paint::diagonal(all, Color::from_hsv(hu, s, 0.5), Color::from_hsv((hu + 0.06).rem_euclid(1.0), s, 0.2)));
    glow(c, w * 0.34, h * 0.45, h * 0.95, Color::from_hsv(hu, s, 0.85), 0.4);
    let (cx, cy, r) = (w * 0.34, h * 0.5, h * 0.36);
    // Bars around the record.
    let n = 120;
    for i in 0..n {
        let k = (i as i32 - n / 2).unsigned_abs() as usize;
        let b = d.bands.get(k * 52 / (n as usize / 2)).copied().unwrap_or(0.0);
        let ang = i as f32 / n as f32 * std::f32::consts::TAU + std::f32::consts::FRAC_PI_2;
        let (r0, r1) = (r + 26.0, r + 32.0 + b * 86.0);
        c.line(cx + ang.cos() * r0, cy + ang.sin() * r0, cx + ang.cos() * r1, cy + ang.sin() * r1, 5.0, Color::WHITE.a(0.25 + 0.6 * b));
    }
    c.shadow(rect(cx - r, cy - r, 2.0 * r, 2.0 * r), r, 110.0, 34.0, Color::BLACK.a(0.6));
    c.circle(cx, cy, r, Color::hex(0x0E0E10));
    let mut q = r * 0.44;
    let mut i = 0;
    while q < r * 0.97 {
        c.ring(cx, cy, q, 1.0, Color::WHITE.a(if i % 9 == 0 { 0.12 } else { 0.045 }));
        q += 5.5;
        i += 1;
    }
    // Light on the grooves stays still while the record turns.
    let face = rect(cx - r, cy - r, 2.0 * r, 2.0 * r);
    c.layer_round(face, r, 1.0);
    for base in [-0.62f32, 2.52] {
        for (sp, al) in [(0.30f32, 0.035), (0.2, 0.045), (0.1, 0.06)] {
            let (a0, a1) = (base - sp, base + sp);
            c.shape(&format!("M{cx} {cy}L{} {}L{} {}Z", cx + a0.cos() * r * 1.2, cy + a0.sin() * r * 1.2, cx + a1.cos() * r * 1.2, cy + a1.sin() * r * 1.2), 0.0, Color::WHITE.a(al));
        }
    }
    c.unlayer();
    let spin = if d.music.playing { t * 33.3 / 60.0 * 360.0 % 360.0 } else { 20.0 };
    c.rotate(spin, cx, cy);
    let k = r * 0.37;
    cover(c, d, rect(cx - k, cy - k, 2.0 * k, 2.0 * k), k);
    c.pop();
    c.ring(cx, cy, k, 5.0, Color::hex(0x0E0E10));
    c.circle(cx, cy, 10.0, Color::hex(0xE9E6E0));
    c.circle(cx, cy, 4.0, Color::hex(0x222226));
    // Arm: rests outside, moves in as the song goes on.
    let (px, py) = (cx + r * 1.2, cy - r * 0.86);
    let prog = if d.music.length > 0.0 { (d.music.position / d.music.length).clamp(0.0, 1.0) as f32 } else { 0.0 };
    c.rotate(if d.music.playing { 12.0 + prog * 17.0 } else { -4.0 }, px, py);
    for (dx, dy, col) in [(6.0, 14.0, Color::BLACK.a(0.28)), (0.0, 0.0, Color::hex(0xD8D6D0))] {
        c.line(px + dx, py - 56.0 + dy, px + dx, py + r * 1.02 + dy, 11.0, col);
        c.line(px + dx, py + r * 1.02 + dy, px - 34.0 + dx, py + r * 1.2 + dy, 11.0, col);
    }
    c.line(px - 24.0, py + r * 1.15, px - 46.0, py + r * 1.27, 26.0, Color::hex(0x2A2A2E));
    c.fill(rect(px - 21.0, py - 86.0, 42.0, 46.0), 9.0, Color::hex(0x3A3A40));
    c.pop();
    c.circle(px, py, 34.0, Color::hex(0x2F2F34));
    c.circle(px, py, 22.0, Color::hex(0xC9C6BF));
    c.circle(px - 5.0, py - 6.0, 9.0, Color::WHITE.a(0.55));
    let x = cx + r * 1.62;
    let tw = w - x - 80.0;
    let (title, artist) = if d.music.active { (d.music.title.as_str(), d.music.artist.as_str()) } else { ("Pon algo de música", "") };
    c.text(title, rect(x, cy - 100.0, tw, 100.0), &Font::new(DISPLAY, 66.0, 700).track(-20.0), Color::WHITE, Align::Left, VAlign::Bottom);
    c.text(artist, rect(x, cy + 8.0, tw, 44.0), &Font::new(DISPLAY, 32.0, 500), Color::WHITE.a(0.82), Align::Left, VAlign::Middle);
    c.text(&d.music.album, rect(x, cy + 54.0, tw, 32.0), &Font::ui(20.0), Color::WHITE.a(0.55), Align::Left, VAlign::Middle);
}
