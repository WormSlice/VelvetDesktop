//! Weather, photographs, drawings, notes and the PC.
use super::time::cap;
use super::{Act, Cx};
use std::f32::consts::{PI, TAU};
use velvet_gfx::canvas::Paint;
use velvet_gfx::{Align, Canvas, Color, Font, Rect, VAlign, rect, ui};

const DISPLAY: &str = "Segoe UI Variable Display";
const SERIF: &str = "Sitka Display";
const HAND: &str = "Ink Free";
const PAPER: Color = Color::hex(0xF7F3EA);
const SUN: Color = Color::hex(0xFFAE2E);
const PENCIL: Color = Color::hex(0x2B2A33);

fn letters(x: &mut Cx, f: impl FnOnce(&mut Cx)) {
    x.ui.c.shadow_begin();
    f(x);
    let halo = if x.ink.luma() > 0.5 { Color::BLACK.a(0.5) } else { Color::WHITE.a(0.6) };
    x.ui.c.shadow_end(6.0, 1.5, halo);
}

// ---------- Weather ----------

#[derive(Clone, Copy, PartialEq)]
enum Sky {
    Clear,
    Some,
    Cloud,
    Fog,
    Rain,
    Snow,
    Storm,
}

fn sky_of(code: u32) -> (Sky, &'static str) {
    match code {
        0 => (Sky::Clear, "Despejado"),
        1 => (Sky::Some, "Casi despejado"),
        2 => (Sky::Some, "Nubes y claros"),
        3 => (Sky::Cloud, "Nublado"),
        45 | 48 => (Sky::Fog, "Niebla"),
        51..=57 => (Sky::Rain, "Llovizna"),
        61 | 63 | 80 | 81 => (Sky::Rain, "Lluvia"),
        65 | 66 | 67 | 82 => (Sky::Rain, "Lluvia fuerte"),
        71..=77 | 85 | 86 => (Sky::Snow, "Nieve"),
        95..=99 => (Sky::Storm, "Tormenta"),
        _ => (Sky::Cloud, "Nublado"),
    }
}

/// Says it is waiting while there is no weather yet.
fn no_weather(x: &mut Cx) -> bool {
    if x.d.weather.is_none() {
        x.put("Esperando el tiempo", x.all(), &Font::new(DISPLAY, 18.0, 500), x.ink.fade(0.7), Align::Center);
        x.after(60.0);
    }
    x.d.weather.is_none()
}

pub fn temperature(x: &mut Cx) {
    if no_weather(x) {
        return;
    }
    let w = x.d.weather.clone().unwrap();
    let f = x.face(Font::new(DISPLAY, 178.0, 200).track(-40.0));
    let s = format!("{:.0}", w.temp);
    x.text(&s, 0.0, -44.0, &f, x.ink, Align::Left);
    let tw = x.ui.c.measure(&s, &f, 1e3).0;
    x.ui.c.ring(tw + 24.0, 30.0, 12.0, 4.0, x.accent);
    x.text(sky_of(w.code).1, 10.0, 166.0, &Font::new(DISPLAY, 25.0, 600), x.ink, Align::Left);
    x.text(&format!("{:.0}° a {:.0}°   en {}", w.min, w.max, w.city), 10.0, 198.0, &Font::new(DISPLAY, 16.0, 500), x.ink.fade(0.78), Align::Left);
    x.after(600.0);
}

fn cloud(c: &Canvas, x: f32, y: f32, k: f32, top: Color, low: Color) {
    let b = rect(x, y - 46.0 * k, 150.0 * k, 86.0 * k);
    let p = Paint::down(b, top, low);
    c.circle(x + 44.0 * k, y + 2.0 * k, 32.0 * k, p.clone());
    c.circle(x + 82.0 * k, y - 14.0 * k, 40.0 * k, p.clone());
    c.circle(x + 118.0 * k, y + 8.0 * k, 27.0 * k, p.clone());
    c.fill(rect(x + 14.0 * k, y + 2.0 * k, 130.0 * k, 34.0 * k), 17.0 * k, p);
}

pub fn sky(x: &mut Cx) {
    if no_weather(x) {
        return;
    }
    let w = x.d.weather.clone().unwrap();
    let t = x.d.time as f32;
    let (kind, name) = sky_of(w.code);
    let (cx, cy) = (112.0, 104.0);
    if matches!(kind, Sky::Clear | Sky::Some) {
        let k = if kind == Sky::Clear { 1.0 } else { 0.8 };
        let (sx, sy) = if kind == Sky::Clear { (cx, cy) } else { (cx + 34.0, cy - 26.0) };
        if w.day {
            x.ui.c.circle(sx, sy, 110.0 * k, Paint::Radial((sx, sy), (110.0 * k, 110.0 * k), vec![(0.3, Color::hex(0xFFC64D).a(0.40)), (1.0, Color::hex(0xFFC64D).a(0.0))]));
            for i in 0..12 {
                let a = i as f32 / 12.0 * TAU + t * 0.10;
                let r = (62.0 + (t * 1.2 + i as f32 * 1.7).sin() * 3.0) * k;
                x.ui.c.line(sx + a.cos() * r, sy + a.sin() * r, sx + a.cos() * (r + 13.0 * k), sy + a.sin() * (r + 13.0 * k), 6.0 * k, Color::hex(0xFFC53D));
            }
            x.ui.c.circle(sx, sy, 46.0 * k, Paint::Radial((sx - 14.0, sy - 16.0), (74.0 * k, 74.0 * k), vec![(0.0, Color::hex(0xFFF0B3)), (0.55, Color::hex(0xFFCB45)), (1.0, Color::hex(0xFF9A2E))]));
        } else {
            let d = format!("M{} {}A{r} {r} 0 1 0 {} {}A{q} {q} 0 0 1 {} {}Z", sx + 8.0 * k, sy - 52.0 * k, sx + 52.0 * k, sy + 14.0 * k, sx + 8.0 * k, sy - 52.0 * k, r = 52.0 * k, q = 46.0 * k);
            x.ui.c.shape(&d, 0.0, Paint::diagonal(rect(sx - 52.0, sy - 52.0, 104.0, 104.0), Color::hex(0xFFF8DF), Color::hex(0xE4C98A)));
            for (i, (dx, dy, s)) in [(56.0, -40.0, 4.0), (78.0, -8.0, 2.6), (34.0, -14.0, 2.2)].into_iter().enumerate() {
                star(&x.ui.c, sx + dx, sy + dy, s * (1.3 + 0.5 * (t * 1.7 + i as f32 * 2.0).sin()), Color::hex(0xFFF3CC));
            }
        }
    }
    if kind != Sky::Clear {
        let gloom = matches!(kind, Sky::Rain | Sky::Storm);
        let drift = (t * 0.5).sin() * 5.0;
        if kind != Sky::Some {
            cloud(&x.ui.c, 62.0 - drift, 82.0, 0.86, Color::hex(if gloom { 0x9AA3B4 } else { 0xDDE3EC }), Color::hex(if gloom { 0x6E778A } else { 0xB9C2D0 }));
        }
        let (a, b) = if gloom { (0xC9D0DC, 0x8D97AA) } else { (0xFFFFFF, 0xCBD4E1) };
        cloud(&x.ui.c, 24.0 + drift, 122.0, 1.06, Color::hex(a), Color::hex(b));
        let n = 9;
        for i in 0..n {
            let px = 48.0 + i as f32 * 15.0 + drift;
            let u = (t * if kind == Sky::Snow { 0.35 } else { 1.5 } + i as f32 * 0.37).fract();
            let y = 162.0 + u * 58.0;
            let k = (u * PI).sin();
            match kind {
                Sky::Rain | Sky::Storm => x.ui.c.line(px, y, px - 4.0, y + 14.0, 3.2, Color::hex(0x5BB8F5).a(k)),
                Sky::Snow => x.ui.c.circle(px + (t + i as f32).sin() * 5.0, y, 3.8, Color::WHITE.a(k)),
                Sky::Fog if i < 4 => x.ui.c.line(40.0 + (i % 2) as f32 * 22.0 + drift * 2.0, 172.0 + i as f32 * 13.0, 170.0 - (i % 2) as f32 * 14.0 + drift * 2.0, 172.0 + i as f32 * 13.0, 5.0, Color::WHITE.a(0.55)),
                _ => {}
            }
        }
        if kind == Sky::Storm && (t * 0.45).fract() < 0.25 {
            x.ui.c.shape("M118 150L96 186L114 186L102 218L138 176L118 176L132 150Z", 0.0, Color::hex(0xFFD84D));
        }
    }
    letters(x, |x| {
        x.text(&format!("{:.0}°", w.temp), 212.0, 48.0, &Font::new(DISPLAY, 78.0, 300).track(-20.0), x.ink, Align::Left);
        let f = Font::new(DISPLAY, 18.0, 600).wrap();
        let h = x.ui.c.measure(name, &f, x.w - 218.0).1;
        x.ui.c.text(name, rect(216.0, 142.0, x.w - 218.0, 50.0), &f, x.ink, Align::Left, VAlign::Top);
        x.text(&w.city, 216.0, 144.0 + h, &Font::new(DISPLAY, 15.0, 500), x.ink.fade(0.75), Align::Left);
    });
    x.after(1.0 / 20.0);
}

/// Small flat drawing of the weather, one colour.
pub fn weather_icon(c: &Canvas, code: u32, day: bool, x: f32, y: f32, k: f32, ink: Color, sun: Color) {
    let kind = sky_of(code).0;
    let disc = |cx: f32, cy: f32, r: f32| {
        c.circle(cx, cy, r, if day { sun } else { ink });
        if day {
            for i in 0..8 {
                let a = i as f32 / 8.0 * TAU;
                c.line(cx + a.cos() * r * 1.42, cy + a.sin() * r * 1.42, cx + a.cos() * r * 1.75, cy + a.sin() * r * 1.75, 2.0 * k, sun);
            }
        }
    };
    let puff = |cx: f32, cy: f32| {
        c.circle(cx - 6.0 * k, cy, 6.5 * k, ink);
        c.circle(cx + 2.0 * k, cy - 4.0 * k, 8.5 * k, ink);
        c.circle(cx + 10.0 * k, cy + 1.0 * k, 5.5 * k, ink);
        c.fill(rect(cx - 12.0 * k, cy, 27.0 * k, 6.8 * k), 3.4 * k, ink);
    };
    match kind {
        Sky::Clear => disc(x, y, 8.0 * k),
        Sky::Some => {
            disc(x + 5.0 * k, y - 6.0 * k, 6.5 * k);
            puff(x - 2.0 * k, y + 5.0 * k);
        }
        _ => puff(x, y - 2.0 * k),
    }
    for i in 0..3 {
        let px = x - 7.0 * k + i as f32 * 8.0 * k;
        match kind {
            Sky::Rain => c.line(px, y + 9.0 * k, px - 2.0 * k, y + 14.0 * k, 2.2 * k, Color::hex(0x5BB8F5)),
            Sky::Snow => c.circle(px, y + 11.5 * k, 1.9 * k, Color::hex(0xCFEAFF)),
            Sky::Fog => c.line(x - 10.0 * k, y + (8.0 + i as f32 * 3.4) * k, x + 12.0 * k, y + (8.0 + i as f32 * 3.4) * k, 1.5 * k, ink.fade(0.7)),
            Sky::Storm if i == 1 => c.shape(&format!("M{} {}l{} {}l{} 0l{} {}l{} {}l{} 0Z", px + 2.0 * k, y + 5.0 * k, -6.0 * k, 8.0 * k, 4.0 * k, -2.0 * k, 6.0 * k, 7.0 * k, -8.0 * k, -4.0 * k), 0.0, sun),
            _ => {}
        }
    }
}

pub fn days(x: &mut Cx) {
    if no_weather(x) {
        return;
    }
    let w = x.d.weather.clone().unwrap();
    let list = &w.days[..w.days.len().min(6)];
    let (lo, hi) = list.iter().fold((99.0f32, -99.0f32), |a, d| (a.0.min(d.1), a.1.max(d.2)));
    let step = x.w / list.len().max(1) as f32;
    for (i, d) in list.iter().enumerate() {
        let cx = (i as f32 + 0.5) * step;
        let name = if i == 0 { "Hoy".into() } else { cap(&crate::Clock::DAYS[d.0 as usize % 7].chars().take(3).collect::<String>()) };
        x.text(&name, cx, 0.0, &Font::new(DISPLAY, 16.0, 600), if i == 0 { x.accent } else { x.ink.fade(0.8) }, Align::Center);
        weather_icon(&x.ui.c, d.3, true, cx, 48.0, 1.15, x.ink, SUN);
        let y = |t: f32| 176.0 - (t - lo) / (hi - lo).max(1.0) * 62.0;
        x.ui.c.line(cx, y(d.2), cx, y(d.1), 5.0, Paint::Linear((0.0, 112.0), (0.0, 178.0), vec![(0.0, x.accent), (1.0, Color::hex(0x5BB8F5))]));
        x.text(&format!("{:.0}°", d.2), cx + 2.0, y(d.2) - 27.0, &Font::new(DISPLAY, 16.0, 600), x.ink, Align::Center);
        x.text(&format!("{:.0}°", d.1), cx + 2.0, y(d.1) + 6.0, &Font::new(DISPLAY, 14.0, 500), x.ink.fade(0.7), Align::Center);
    }
    x.after(600.0);
}

pub fn hours(x: &mut Cx) {
    if no_weather(x) {
        return;
    }
    let w = x.d.weather.clone().unwrap();
    let list = &w.hours[..w.hours.len().min(9)];
    let (lo, hi) = list.iter().fold((99.0f32, -99.0f32), |a, d| (a.0.min(d.1), a.1.max(d.1)));
    let step = x.w / list.len().max(1) as f32;
    let pts: Vec<(f32, f32)> = list.iter().enumerate().map(|(i, d)| ((i as f32 + 0.5) * step, 112.0 - (d.1 - lo) / (hi - lo).max(1.0) * 48.0)).collect();
    x.ui.c.area(&pts, 150.0, Paint::Linear((0.0, 60.0), (0.0, 150.0), vec![(0.0, x.accent.a(0.32)), (1.0, x.accent.a(0.0))]));
    x.ui.c.curve(&pts, 3.0, x.accent);
    for (i, (d, p)) in list.iter().zip(&pts).enumerate() {
        x.ui.c.circle(p.0, p.1, if i == 0 { 6.0 } else { 3.6 }, x.ink);
        x.text(&format!("{:.0}°", d.1), p.0 + 2.0, p.1 - 32.0, &Font::new(DISPLAY, 16.0, 600), x.ink, Align::Center);
        let day = d.0 as u32 * 60 >= w.sunrise && (d.0 as u32 * 60) < w.sunset;
        weather_icon(&x.ui.c, d.2, day, p.0, 142.0, 0.8, x.ink.fade(0.9), SUN);
        x.text(&if i == 0 { "Ahora".into() } else { format!("{}:00", d.0) }, p.0, 164.0, &Font::new(DISPLAY, 14.0, 500), x.ink.fade(0.75), Align::Center);
    }
    x.after(600.0);
}

pub fn sun(x: &mut Cx) {
    if no_weather(x) {
        return;
    }
    let w = x.d.weather.clone().unwrap();
    let now = x.d.now.hour as f32 * 60.0 + x.d.now.minute as f32;
    let (rise, set) = (w.sunrise as f32, (w.sunset as f32).max(w.sunrise as f32 + 1.0));
    let mid = (rise + set) / 2.0;
    let half = (set - rise) / 2.0;
    let base = 128.0;
    let y = |m: f32| base - ((m - mid) / half * PI / 2.0).cos() * 92.0;
    let (from, to) = ((mid - half * 1.35).max(0.0), (mid + half * 1.35).min(1440.0));
    let at = |m: f32| 14.0 + (m.clamp(from, to) - from) / (to - from) * (x.w - 28.0);
    let pts: Vec<(f32, f32)> = (0..=48).map(|i| from + (to - from) * i as f32 / 48.0).map(|m| (at(m), y(m))).collect();
    x.ui.c.line(0.0, base, x.w, base, 1.2, x.ink.fade(0.35));
    // Under the horizon the road is lost.
    x.ui.c.curve(&pts, 2.4, Paint::Linear((0.0, base - 4.0), (0.0, base + 24.0), vec![(0.0, x.ink.fade(0.45)), (1.0, x.ink.a(0.0))]));
    let mut done: Vec<(f32, f32)> = (0..=24).map(|i| rise + (now.clamp(rise, set) - rise) * i as f32 / 24.0).map(|m| (at(m), y(m))).collect();
    done.dedup();
    if done.len() > 2 {
        x.ui.c.curve(&done, 4.0, x.accent);
    }
    let up = now >= rise && now <= set;
    let (sx, sy) = (at(now), y(now).min(base + 12.0));
    x.ui.c.circle(sx, sy, 26.0, Paint::Radial((sx, sy), (26.0, 26.0), vec![(0.2, x.accent.a(if up { 0.6 } else { 0.2 })), (1.0, x.accent.a(0.0))]));
    x.ui.c.circle(sx, sy, 10.0, if up { x.accent } else { x.ink });
    let clock = |m: u32| format!("{}:{:02}", m / 60, m % 60);
    let f = Font::new(DISPLAY, 24.0, 600);
    x.text(&clock(w.sunrise), 8.0, 146.0, &f, x.ink, Align::Left);
    x.text("Amanece", 8.0, 178.0, &Font::new(DISPLAY, 14.0, 500), x.ink.fade(0.7), Align::Left);
    x.text(&clock(w.sunset), x.w - 8.0, 146.0, &f, x.ink, Align::Right);
    x.text("Anochece", x.w - 8.0, 178.0, &Font::new(DISPLAY, 14.0, 500), x.ink.fade(0.7), Align::Right);
    let left = if up { set - now } else { (rise - now).rem_euclid(1440.0) } as u32;
    let much = if left < 60 { format!("{left} min") } else { format!("{} h {} min", left / 60, left % 60) };
    let s = if up { format!("quedan {much} de luz") } else { format!("faltan {much} para el sol") };
    x.text(&s, x.w / 2.0, 154.0, &Font::new(DISPLAY, 15.0, 500), x.ink.fade(0.85), Align::Center);
    x.next_minute();
}

// ---------- Photographs ----------

/// One of the person's photographs, or a drawn landscape until they choose it.
fn photo(x: &mut Cx, n: usize, r: Rect) {
    let path = x.opt("photos").lines().nth(n).unwrap_or("").to_owned();
    let img = if path.is_empty() { None } else { (x.picture)(&path, 900) };
    match img {
        Some(i) => x.ui.c.cover(&i, r, 0.0, 1.0),
        None => landscape(&x.ui.c, n, r),
    }
}

fn landscape(c: &Canvas, n: usize, r: Rect) {
    let sets = [[0xFFB88C, 0xDE6262, 0x8E3B5E, 0x4B2142], [0x9BD5E8, 0x4F9DC0, 0x2E6C7E, 0x173D49], [0xF7D794, 0xA3B18A, 0x588157, 0x344E41]];
    let [a, b, d, e] = sets[n % 3].map(Color::hex);
    c.clip(r);
    c.fill(r, 0.0, Paint::down(r, b.mix(a, 0.2), a));
    c.circle(r.x + r.w * 0.68, r.y + r.h * 0.40, r.w * 0.13, Color::WHITE.a(0.9));
    let hill = |y: f32, h: f32, p: f32, color: Color| {
        let pts: Vec<(f32, f32)> = (0..=16).map(|i| i as f32 / 16.0).map(|u| (r.x + u * r.w, r.y + r.h * (y + h * (u * 5.0 + p).sin() * 0.6 + h * (u * 11.0 + p * 2.0).sin() * 0.25))).collect();
        c.area(&pts, r.bottom() + 2.0, color);
    };
    hill(0.62, 0.10, 0.5, b.mix(d, 0.45));
    hill(0.74, 0.08, 2.4, d);
    hill(0.88, 0.07, 4.4, e);
    c.unclip();
}

/// Without a photograph, a click opens the editor to choose one.
fn choose(x: &mut Cx, r: Rect) {
    if x.area("photo", r).clicked && x.opt("photos").is_empty() {
        x.acts.push(Act::Edit);
    }
}

pub fn polaroid(x: &mut Cx) {
    let r = rect(34.0, 34.0, 232.0, 284.0);
    x.ui.c.rotate(-4.5, r.cx(), r.cy());
    x.ui.c.shadow(r, 4.0, 26.0, 12.0, Color::BLACK.a(0.42));
    x.ui.c.fill(r, 4.0, Paint::down(r, Color::hex(0xFDFBF6), Color::hex(0xEEE9DF)));
    let p = rect(r.x + 14.0, r.y + 14.0, r.w - 28.0, r.w - 28.0);
    photo(x, 0, p);
    x.ui.c.fill(p, 0.0, Paint::diagonal(p, Color::WHITE.a(0.18), Color::WHITE.a(0.0)));
    x.ui.c.stroke(p, 0.0, 1.0, Color::BLACK.a(0.12));
    let s = x.say("text", "un buen día").to_owned();
    let f = x.fit(&s, Font::new(HAND, 30.0, 700), r.w - 36.0);
    x.put(&s, rect(r.x, p.bottom() + 4.0, r.w, r.bottom() - p.bottom() - 6.0), &f, PENCIL, Align::Center);
    // Adhesive tape.
    x.ui.c.rotate(3.0, r.cx(), r.y);
    let t = rect(r.cx() - 46.0, r.y - 14.0, 92.0, 28.0);
    x.ui.c.fill(t, 1.5, Paint::across(t, Color::hex(0xF2E6BD).a(0.78), Color::hex(0xE4D49E).a(0.66)));
    x.ui.c.pop();
    x.ui.c.pop();
    choose(x, r);
    x.after(3600.0);
}

pub fn strip(x: &mut Cx) {
    let r = rect(28.0, 20.0, 134.0, 460.0);
    x.ui.c.rotate(3.0, r.cx(), r.cy());
    x.ui.c.shadow(r, 5.0, 26.0, 12.0, Color::BLACK.a(0.42));
    x.ui.c.fill(r, 5.0, Color::hex(0xFAF7F0));
    let h = (r.h - 60.0) / 3.0;
    for i in 0..3 {
        let p = rect(r.x + 10.0, r.y + 10.0 + i as f32 * (h + 8.0), r.w - 20.0, h);
        photo(x, i, p);
        x.ui.c.stroke(p, 0.0, 1.0, Color::BLACK.a(0.12));
    }
    let c = x.d.now;
    x.text(&format!("{:02} {:02} {}", c.day, c.month, c.year), r.cx(), r.bottom() - 29.0, &Font::new(HAND, 16.0, 700), PENCIL.a(0.8), Align::Center);
    x.ui.c.pop();
    choose(x, r);
    x.next_minute();
}

pub fn shape(x: &mut Cx) {
    let r = rect(24.0, 24.0, 252.0, 332.0);
    let sq = rect(24.0, 64.0, 252.0, 252.0);
    let (r, d) = match x.opt("shape") {
        "Flor" => (sq, petals(sq, 8, 0.13)),
        "Piedra" => (sq, petals(sq, 3, 0.10)),
        "Círculo" => (sq, petals(sq, 1, 0.0)),
        _ => {
            let k = r.w / 2.0;
            (r, format!("M{} {}L{} {}A{k} {k} 0 0 1 {} {}L{} {}Z", r.x, r.bottom(), r.x, r.y + k, r.right(), r.y + k, r.right(), r.bottom()))
        }
    };
    // Its shadow has the same shape.
    x.ui.c.shadow_begin();
    x.ui.c.shape(&d, 0.0, Color::BLACK);
    x.ui.c.shadow_end(16.0, 10.0, Color::BLACK.a(0.45));
    x.ui.c.translate(9.0, -9.0);
    x.ui.c.shape(&d, 2.0, x.accent);
    x.ui.c.pop();
    if let Some(g) = x.ui.c.geometry(&d) {
        x.ui.c.layer(Some(&g), 1.0);
        photo(x, 0, r);
        x.ui.c.unlayer();
    }
    choose(x, r);
    x.after(3600.0);
}

/// A closed shape with soft waves around a circle.
fn petals(r: Rect, n: i32, deep: f32) -> String {
    let k = r.w / 2.0 / (1.0 + deep);
    let mut d = String::new();
    for i in 0..180 {
        let a = i as f32 / 180.0 * TAU;
        let q = k * (1.0 + deep * (a * n as f32 + 0.6).cos());
        d += &format!("{}{:.2} {:.2}", if i == 0 { "M" } else { "L" }, r.cx() + a.cos() * q, r.cy() + a.sin() * q);
    }
    d + "Z"
}

// ---------- Drawings ----------

/// Sits looking at the pointer. The tail and the eyes are never still.
pub fn cat(x: &mut Cx) {
    let t = x.d.time as f32;
    let fur = Color::hex(0x1B1A21);
    let light = Color::hex(0x34323E);
    let cx = 112.0;
    x.ui.c.circle(cx + 6.0, 232.0, 78.0, Paint::Radial((cx + 6.0, 232.0), (78.0, 11.0), vec![(0.0, Color::BLACK.a(0.34)), (1.0, Color::BLACK.a(0.0))]));
    let sway = (t * 1.3).sin() * 9.0 + (t * 0.47).sin() * 8.0;
    x.ui.c.curve(&[(cx + 40.0, 218.0), (cx + 84.0, 214.0), (cx + 104.0, 178.0 + sway * 0.3), (cx + 92.0 + sway * 0.5, 142.0), (cx + 104.0 + sway, 116.0)], 15.0, fur);
    let breath = (t * 1.6).sin() * 1.2;
    x.ui.c.shape(&format!("M{} 230C{} 176 {} 122 {} 116C{} 122 {} 176 {} 230Z", cx - 58.0, cx - 64.0 - breath, cx - 40.0, cx, cx + 40.0, cx + 64.0 + breath, cx + 58.0), 0.0, Paint::down(rect(0.0, 116.0, 10.0, 114.0), light, fur));
    x.ui.c.fill(rect(cx - 38.0, 212.0, 34.0, 20.0), 10.0, light);
    x.ui.c.fill(rect(cx + 4.0, 212.0, 34.0, 20.0), 10.0, light);
    // The head turns a little towards the pointer.
    let (lx, ly) = x.look;
    let far = (lx * lx + ly * ly).sqrt().max(1.0);
    let k = (far / 160.0).min(1.0);
    let hx = x.ui.spring(ui::id("hx"), lx / far * k * 7.0, 0.5, 0.8);
    let hy = x.ui.spring(ui::id("hy"), ly / far * k * 5.0, 0.5, 0.8);
    let (hx, hy) = (cx + hx, 88.0 + hy);
    let ear = (t * 0.7).sin().powi(24) * 7.0;
    for (s, e) in [(-1.0, 0.0), (1.0, ear)] {
        x.ui.c.shape(&format!("M{} {}L{} {}L{} {}Z", hx + s * 47.0, hy - 6.0, hx + s * (45.0 + e), hy - 60.0 + e * 0.6, hx + s * 8.0, hy - 38.0), 0.0, fur);
        x.ui.c.shape(&format!("M{} {}L{} {}L{} {}Z", hx + s * 40.0, hy - 18.0, hx + s * (41.0 + e), hy - 49.0 + e * 0.6, hx + s * 19.0, hy - 36.0), 0.0, Color::hex(0x7C4F63));
    }
    x.ui.c.shape(&format!("M{} {}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} {} {} {} {}Z", hx - 52.0, hy, hx - 52.0, hy - 30.0, hx - 28.0, hy - 44.0, hx, hy - 44.0, hx + 28.0, hy - 44.0, hx + 52.0, hy - 30.0, hx + 52.0, hy, hx + 52.0, hy + 28.0, hx + 28.0, hy + 40.0, hx, hy + 40.0, hx - 28.0, hy + 40.0, hx - 52.0, hy + 28.0, hx - 52.0, hy), 0.0, Paint::down(rect(0.0, hy - 44.0, 1.0, 84.0), light, fur));
    let blink = ((t * 0.23).fract() * 34.0 - 1.0).abs().min(1.0);
    for s in [-1.0, 1.0] {
        let (ex, ey) = (hx + s * 22.0, hy + 1.0);
        x.ui.c.fill(rect(ex - 13.0, ey - 14.0 * blink - 0.8, 26.0, 28.0 * blink + 1.6), 13.0, x.accent);
        let (px, py) = (lx / far * k * 6.0, ly / far * k * 6.0);
        let night = !(7..20).contains(&x.d.now.hour);
        let w = if night { 15.0 } else { 7.0 };
        x.ui.c.fill(rect(ex + px - w / 2.0, ey + py - 9.5 * blink, w, 19.0 * blink), w / 2.0, Color::hex(0x0C0B10));
        if blink > 0.6 {
            x.ui.c.circle(ex + px - 2.5, ey + py - 5.0, 2.4, Color::WHITE);
        }
    }
    x.ui.c.shape(&format!("M{} {}L{} {}L{} {}Z", hx - 5.0, hy + 17.0, hx + 5.0, hy + 17.0, hx, hy + 22.5), 1.0, Color::hex(0xD98A9E));
    x.ui.c.curve(&[(hx - 9.0, hy + 27.0), (hx - 4.5, hy + 29.0), (hx, hy + 24.0), (hx + 4.5, hy + 29.0), (hx + 9.0, hy + 27.0)], 1.8, Color::WHITE.a(0.4));
    for s in [-1.0, 1.0] {
        for i in 0..3 {
            let y = hy + 15.0 + i as f32 * 5.5;
            x.ui.c.line(hx + s * 25.0, y, hx + s * 62.0, y - 7.0 + i as f32 * 6.5, 1.2, Color::WHITE.a(0.4));
        }
    }
    x.after(1.0 / 24.0);
}

/// Each leaf moves on its own, as if there were a little air.
pub fn plant(x: &mut Cx) {
    let t = x.d.time as f32;
    let (cx, soil) = (120.0, 232.0);
    let greens = [0x2F6B4F, 0x3F8A63, 0x5BA97A, 0x28594A];
    x.ui.c.circle(cx, 316.0, 74.0, Paint::Radial((cx, 316.0), (74.0, 10.0), vec![(0.0, Color::BLACK.a(0.34)), (1.0, Color::BLACK.a(0.0))]));
    for (i, (lean, h, k)) in [(-62.0, 104.0, 0.9), (60.0, 116.0, 0.95), (-34.0, 158.0, 1.05), (36.0, 170.0, 1.1), (-86.0, 58.0, 0.74), (84.0, 64.0, 0.76), (2.0, 196.0, 1.15)].into_iter().enumerate() {
        let s = (t * 0.8 + i as f32 * 1.3).sin() * 4.0 + (t * 0.31 + i as f32).sin() * 3.0;
        let (tx, ty) = (cx + lean + s, soil - h + s.abs() * 0.2);
        x.ui.c.curve(&[(cx + lean * 0.06, soil + 8.0), (cx + lean * 0.30, soil - h * 0.45), (tx, ty)], 3.6, Color::hex(0x2B5A44));
        let angle = (lean / h * 46.0).clamp(-64.0, 64.0) + s * 0.8;
        x.ui.c.rotate(angle, tx, ty);
        let (w, l) = (27.0 * k, 66.0 * k);
        let g = Color::hex(greens[i % 4]);
        let b = ty + 14.0;
        x.ui.c.shape(&format!("M{tx} {b}C{} {} {} {} {tx} {}C{} {} {} {} {tx} {b}Z", tx - w * 1.5, b - l * 0.30, tx - w * 0.9, b - l * 0.86, b - l, tx + w * 0.9, b - l * 0.86, tx + w * 1.5, b - l * 0.30), 0.0, Paint::across(rect(tx - w, b - l, w * 2.0, l), g.mix(Color::WHITE, 0.12), g.mix(Color::BLACK, 0.16)));
        x.ui.c.line(tx, b - 4.0, tx, b - l * 0.86, 1.4, Color::WHITE.a(0.28));
        for n in 1..4 {
            let y = b - l * (0.12 + n as f32 * 0.19);
            for s in [-1.0, 1.0] {
                x.ui.c.line(tx, y, tx + s * w * 0.62, y - l * 0.13, 0.9, Color::WHITE.a(0.18));
            }
        }
        x.ui.c.pop();
    }
    let pot = x.accent;
    let body = rect(cx - 52.0, soil, 104.0, 84.0);
    x.ui.c.shape(&format!("M{} {}L{} {}Q{} {} {} {}L{} {}Q{} {} {} {}L{} {}Z", cx - 50.0, soil + 10.0, cx - 39.0, soil + 76.0, cx - 37.0, soil + 84.0, cx - 29.0, soil + 84.0, cx + 29.0, soil + 84.0, cx + 37.0, soil + 84.0, cx + 39.0, soil + 76.0, cx + 50.0, soil + 10.0), 0.0, Paint::across(body, pot.mix(Color::WHITE, 0.14), pot.mix(Color::BLACK, 0.24)));
    let rim = rect(cx - 56.0, soil - 4.0, 112.0, 20.0);
    x.ui.c.fill(rim, 6.0, Paint::across(rim, pot.mix(Color::WHITE, 0.24), pot.mix(Color::BLACK, 0.12)));
    x.after(1.0 / 20.0);
}

fn star(c: &Canvas, x: f32, y: f32, r: f32, color: Color) {
    let q = r * 0.22;
    let mut d = String::new();
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU - PI / 2.0;
        let k = if i % 2 == 0 { r } else { q };
        d += &format!("{}{:.2} {:.2}", if i == 0 { "M" } else { "L" }, x + a.cos() * k, y + a.sin() * k);
    }
    c.shape(&(d + "Z"), 0.0, color);
}

type Figure = (&'static str, &'static [(f32, f32, f32)], &'static [(usize, usize)]);

/// Stars in a square of 100: place and size, and which are joined.
const SIGNS: [Figure; 12] = [
    ("Aries", &[(10.0, 62.0, 1.0), (56.0, 34.0, 1.6), (78.0, 40.0, 1.3), (88.0, 54.0, 0.9)], &[(0, 1), (1, 2), (2, 3)]),
    ("Tauro", &[(4.0, 10.0, 1.2), (14.0, 32.0, 1.0), (42.0, 50.0, 1.0), (52.0, 58.0, 1.9), (60.0, 52.0, 1.0), (66.0, 44.0, 1.0), (58.0, 66.0, 0.9), (80.0, 62.0, 0.9), (94.0, 76.0, 1.0)], &[(0, 4), (4, 5), (1, 3), (3, 6), (6, 7), (5, 7), (7, 8)]),
    ("Géminis", &[(26.0, 8.0, 1.7), (52.0, 10.0, 1.7), (30.0, 30.0, 0.9), (54.0, 34.0, 0.9), (22.0, 56.0, 1.0), (58.0, 58.0, 1.1), (14.0, 84.0, 1.2), (34.0, 88.0, 0.9), (54.0, 88.0, 1.3), (76.0, 82.0, 0.9)], &[(0, 2), (2, 4), (4, 6), (4, 7), (1, 3), (3, 5), (5, 8), (5, 9), (2, 3)]),
    ("Cáncer", &[(48.0, 8.0, 1.1), (50.0, 40.0, 1.0), (52.0, 54.0, 1.2), (20.0, 82.0, 1.3), (82.0, 88.0, 1.5)], &[(0, 1), (1, 2), (2, 3), (2, 4)]),
    ("Leo", &[(70.0, 74.0, 1.9), (68.0, 56.0, 1.0), (58.0, 42.0, 1.3), (64.0, 24.0, 1.0), (80.0, 16.0, 1.0), (88.0, 26.0, 1.0), (24.0, 50.0, 1.2), (22.0, 66.0, 1.0), (6.0, 72.0, 1.6)], &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (2, 6), (6, 8), (8, 7), (7, 0), (6, 7)]),
    ("Virgo", &[(46.0, 88.0, 1.9), (52.0, 62.0, 1.0), (60.0, 44.0, 1.4), (48.0, 34.0, 1.0), (44.0, 10.0, 1.2), (78.0, 34.0, 1.0), (92.0, 18.0, 1.0), (28.0, 60.0, 1.0), (8.0, 62.0, 1.0), (30.0, 82.0, 0.9)], &[(0, 1), (1, 2), (2, 3), (3, 4), (2, 5), (5, 6), (3, 7), (7, 8), (0, 9)]),
    ("Libra", &[(54.0, 10.0, 1.5), (28.0, 34.0, 1.2), (74.0, 40.0, 1.5), (24.0, 68.0, 1.0), (22.0, 86.0, 0.9), (72.0, 74.0, 1.0)], &[(0, 1), (0, 2), (1, 2), (1, 3), (3, 4), (2, 5)]),
    ("Escorpio", &[(88.0, 14.0, 1.2), (92.0, 28.0, 1.3), (90.0, 42.0, 1.1), (68.0, 34.0, 1.9), (60.0, 44.0, 1.0), (48.0, 66.0, 1.0), (46.0, 82.0, 1.0), (30.0, 92.0, 1.0), (14.0, 84.0, 1.0), (10.0, 70.0, 1.5), (18.0, 66.0, 1.1)], &[(0, 3), (1, 3), (2, 3), (3, 4), (4, 5), (5, 6), (6, 7), (7, 8), (8, 9), (9, 10)]),
    ("Sagitario", &[(70.0, 26.0, 1.0), (62.0, 48.0, 1.3), (68.0, 72.0, 1.5), (44.0, 40.0, 1.1), (30.0, 44.0, 1.4), (24.0, 60.0, 1.2), (40.0, 62.0, 1.1), (90.0, 54.0, 1.1), (16.0, 28.0, 0.9)], &[(0, 1), (1, 2), (0, 3), (3, 1), (3, 4), (4, 5), (5, 6), (6, 2), (6, 3), (1, 7), (7, 2), (4, 8)]),
    ("Capricornio", &[(88.0, 18.0, 1.3), (84.0, 30.0, 1.4), (62.0, 72.0, 1.0), (52.0, 82.0, 1.0), (30.0, 62.0, 1.0), (10.0, 44.0, 1.5), (22.0, 42.0, 1.1), (46.0, 40.0, 1.0)], &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6), (6, 7), (7, 1)]),
    ("Acuario", &[(88.0, 40.0, 1.1), (66.0, 32.0, 1.4), (44.0, 20.0, 1.4), (34.0, 22.0, 1.0), (28.0, 16.0, 1.1), (22.0, 24.0, 1.0), (30.0, 48.0, 1.0), (22.0, 70.0, 1.0), (40.0, 86.0, 1.1), (52.0, 58.0, 1.0)], &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (3, 6), (6, 7), (7, 8), (2, 9)]),
    ("Piscis", &[(10.0, 12.0, 1.0), (16.0, 26.0, 1.0), (22.0, 44.0, 1.0), (18.0, 84.0, 1.6), (40.0, 70.0, 1.0), (62.0, 62.0, 1.0), (78.0, 58.0, 1.1), (90.0, 52.0, 1.0), (94.0, 64.0, 1.0), (84.0, 70.0, 1.0)], &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6), (6, 7), (7, 8), (8, 9), (9, 6)]),
];

/// The sign of a date, 0 = Aries.
fn sign_of(month: u32, day: u32) -> usize {
    const FROM: [(u32, u32); 12] = [(3, 21), (4, 20), (5, 21), (6, 21), (7, 23), (8, 23), (9, 23), (10, 23), (11, 22), (12, 22), (1, 20), (2, 19)];
    (0..12).find(|i| {
        let (a, b) = (FROM[*i], FROM[(i + 1) % 12]);
        (month, day) >= a && (month == a.0 || (month, day) < b) || ((month, day) < b && month == b.0)
    })
    .unwrap_or(9)
}

#[test]
fn signs_change_on_their_day() {
    let name = |m, d| SIGNS[sign_of(m, d)].0;
    assert_eq!([name(3, 20), name(3, 21), name(12, 31), name(1, 19), name(1, 20), name(2, 19), name(7, 23)], ["Piscis", "Aries", "Capricornio", "Capricornio", "Acuario", "Piscis", "Leo"]);
    assert!(SIGNS.iter().all(|s| s.2.iter().all(|l| l.0 < s.1.len() && l.1 < s.1.len())));
}

pub fn stars(x: &mut Cx) {
    let t = x.d.time as f32;
    let n = SIGNS.iter().position(|s| s.0 == x.opt("sign")).unwrap_or_else(|| sign_of(x.d.now.month, x.d.now.day));
    let (name, dots, lines) = SIGNS[n];
    let at = |i: usize| (40.0 + dots[i].0 * 3.2, 14.0 + dots[i].1 * 2.24);
    for (a, b) in lines {
        let (p, q) = (at(*a), at(*b));
        // The lines do not touch the stars.
        let l = ((q.0 - p.0).powi(2) + (q.1 - p.1).powi(2)).sqrt().max(1.0);
        let (ux, uy) = ((q.0 - p.0) / l * 9.0, (q.1 - p.1) / l * 9.0);
        x.ui.c.line(p.0 + ux, p.1 + uy, q.0 - ux, q.1 - uy, 1.2, x.ink.fade(0.42));
    }
    for (i, d) in dots.iter().enumerate() {
        let (px, py) = at(i);
        let k = d.2 * (1.0 + 0.16 * (t * (0.9 + i as f32 * 0.13) + i as f32 * 2.1).sin());
        x.ui.c.circle(px, py, 12.0 * k, Paint::Radial((px, py), (12.0 * k, 12.0 * k), vec![(0.0, x.accent.a(0.45)), (1.0, x.accent.a(0.0))]));
        if d.2 > 1.25 { star(&x.ui.c, px, py, 9.0 * k, x.accent) } else { x.ui.c.circle(px, py, 2.6 * k, x.accent) }
    }
    x.text(name, x.w / 2.0, 258.0, &Font { italic: true, ..Font::new(SERIF, 26.0, 400) }, x.ink, Align::Center);
    x.after(1.0 / 12.0);
}

// ---------- Notes and goals ----------

pub fn paper(x: &mut Cx) {
    let r = rect(28.0, 24.0, 234.0, 234.0);
    let c = x.accent;
    x.ui.c.rotate(2.2, r.cx(), r.cy());
    x.ui.c.shadow(rect(r.x + 6.0, r.y + 10.0, r.w - 16.0, r.h - 6.0), 6.0, 22.0, 12.0, Color::BLACK.a(0.42));
    // The lower right corner lifts.
    let k = 42.0;
    x.ui.c.shape(&format!("M{} {}L{} {}L{} {}Q{} {} {} {}L{} {}Z", r.x, r.y, r.right(), r.y, r.right(), r.bottom() - k, r.right() - 10.0, r.bottom() - 12.0, r.right() - k, r.bottom(), r.x, r.bottom()), 0.0, Paint::down(r, c.mix(Color::BLACK, 0.05), c.mix(Color::WHITE, 0.14)));
    x.ui.c.shape(&format!("M{} {}Q{} {} {} {}Q{} {} {} {}Z", r.right(), r.bottom() - k, r.right() - 10.0, r.bottom() - 12.0, r.right() - k, r.bottom(), r.right() - k + 6.0, r.bottom() - k + 2.0, r.right(), r.bottom() - k), 0.0, Paint::diagonal(rect(r.right() - k, r.bottom() - k, k, k), c.mix(Color::BLACK, 0.20), c.mix(Color::WHITE, 0.30)));
    x.ui.c.fill(rect(r.x, r.y, r.w, 30.0), 0.0, Color::BLACK.a(0.045));
    let s = x.say("text", "Escribe aquí lo que no quieres olvidar").to_owned();
    let mut f = Font::new(HAND, 27.0, 700).wrap().lead(1.18);
    let b = rect(r.x + 18.0, r.y + 40.0, r.w - 34.0, r.h - 66.0);
    while x.ui.c.measure(&s, &f, b.w).1 > b.h && f.size > 13.0 {
        f = f.size(f.size - 1.0);
    }
    x.ui.c.text(&s, b, &f, if c.luma() > 0.4 { PENCIL } else { PAPER }, Align::Left, VAlign::Top);
    x.ui.c.pop();
    if x.area("note", r).clicked {
        x.acts.push(Act::Edit);
    }
    x.after(3600.0);
}

pub fn todo(x: &mut Cx) {
    let title = x.say("title", "Hoy").to_owned();
    x.text(&title, 8.0, 0.0, &Font::new(HAND, 40.0, 700), x.ink, Align::Left);
    let raw = x.say("items", "Regar las plantas\n+Mandar el correo\nSalir a caminar").to_owned();
    let mut lines: Vec<String> = raw.lines().filter(|l| !l.trim().is_empty()).map(|l| l.to_owned()).collect();
    let step = (260.0 / lines.len().max(1) as f32).clamp(26.0, 42.0);
    let mut flip = None;
    for (i, l) in lines.iter().take(10).enumerate() {
        let (done, s) = l.strip_prefix('+').map_or((false, l.as_str()), |s| (true, s));
        let y = 62.0 + i as f32 * step;
        let a = x.area(&format!("item{i}"), rect(0.0, y, x.w, step));
        let k = x.ui.spring(ui::id(("done", i)), done as u8 as f32, 0.35, 1.0).clamp(0.0, 1.0);
        let h = x.ui.on(ui::id(("over", i)), a.hover);
        let (bx, by) = (10.0, y + step / 2.0 - 9.0);
        // A box drawn by hand.
        x.ui.c.shape(&format!("M{bx} {}Q{} {} {} {by}Q{} {} {} {}Q{} {} {} {}Q{} {} {bx} {}", by + 1.0, bx + 9.0, by - 1.5, bx + 18.0, bx + 19.5, by + 9.0, bx + 17.0, by + 18.0, bx + 8.0, by + 19.0, bx + 0.5, by + 17.5, bx - 1.0, by + 9.0, by + 1.0), 2.0, x.ink.fade(0.65 + 0.35 * h));
        if k > 0.02 {
            let p = [(bx + 3.0, by + 9.0), (bx + 8.0, by + 15.0), (bx + 23.0, by - 5.0)];
            x.ui.c.curve(&p[..if k > 0.4 { 3 } else { 2 }], 3.4, x.accent);
        }
        let f = Font::new(HAND, (step * 0.62).min(25.0), 700);
        let w = x.ui.c.measure(s, &f, x.w - 48.0).0.min(x.w - 48.0);
        x.put(s, rect(42.0, y, x.w - 46.0, step), &f, x.ink.fade(1.0 - 0.45 * k), Align::Left);
        if k > 0.02 {
            x.ui.c.curve(&[(40.0, by + 11.0), (40.0 + w * 0.5 * k, by + 8.5), (42.0 + w * k, by + 11.5)], 2.0, x.accent.fade(0.9));
        }
        if a.clicked {
            flip = Some(i);
        }
    }
    if let Some(i) = flip {
        lines[i] = match lines[i].strip_prefix('+') {
            Some(s) => s.into(),
            None => format!("+{}", lines[i]),
        };
        x.acts.push(Act::Set("items", lines.join("\n")));
    }
    x.after(3600.0);
}

/// Old sayings, of nobody and everybody: one a day.
const SAYINGS: [&str; 24] = [
    "Poco a poco se va lejos", "Quien mucho abarca, poco aprieta", "No hay mal que por bien no venga", "El que busca, encuentra", "Más vale tarde que nunca", "A mal tiempo, buena cara", "Donde hay voluntad, hay camino",
    "Hoy es un buen día para empezar", "La práctica hace al maestro", "Quien siembra, recoge", "Despacio, que tengo prisa", "Lo bueno, si breve, dos veces bueno", "Grano a grano se llena el granero", "Cada día trae su afán", "Después de la tormenta llega la calma",
    "Querer es poder", "Del dicho al hecho hay un trecho", "El camino se hace andando", "Nunca es tarde si la dicha es buena", "Mañana será otro día", "Menos es más", "La paciencia es la madre de la ciencia", "Obras son amores", "Todo llega para quien sabe esperar",
];

pub fn quote(x: &mut Cx) {
    let own = x.opt("text").trim().to_owned();
    let s = if own.is_empty() { SAYINGS[x.d.now.epoch_day().rem_euclid(24) as usize].to_owned() } else { own };
    let author = x.opt("author").to_owned();
    let mut f = x.face(Font { italic: true, ..Font::new(SERIF, 44.0, 400) }).wrap().lead(1.14);
    let b = rect(48.0, 12.0, x.w - 56.0, if author.is_empty() { 200.0 } else { 168.0 });
    while x.ui.c.measure(&s, &f, b.w).1 > b.h && f.size > 15.0 {
        f = f.size(f.size - 1.5);
    }
    let h = x.ui.c.measure(&s, &f, b.w).1;
    x.text("“", 0.0, -20.0, &Font::new(SERIF, 104.0, 700), x.accent, Align::Left);
    x.ui.c.text(&s, b, &f, x.ink, Align::Left, VAlign::Top);
    if !author.is_empty() {
        x.text(&author, 50.0, b.y + h + 8.0, &Font::new(DISPLAY, 17.0, 600), x.accent, Align::Left);
    }
    x.next_minute();
}

pub fn habit(x: &mut Cx) {
    let today = x.d.now.epoch_day();
    let mut days: Vec<i64> = x.opt("days").split(' ').filter_map(|d| d.parse().ok()).collect();
    // How many in a row, up to today or yesterday.
    let mut run = 0;
    let mut d = if days.contains(&today) { today } else { today - 1 };
    while days.contains(&d) {
        run += 1;
        d -= 1;
    }
    let title = x.say("title", "Leer un rato").to_owned();
    x.text(&title, 8.0, 0.0, &x.fit(&title, Font::new(DISPLAY, 26.0, 700), 220.0), x.ink, Align::Left);
    let big = Font::new(DISPLAY, 46.0, 700);
    x.text(&run.to_string(), x.w - 8.0, -14.0, &big, x.accent, Align::Right);
    x.text(if run == 1 { "día seguido" } else { "días seguidos" }, x.w - 8.0, 40.0, &Font::new(DISPLAY, 14.0, 500), x.ink.fade(0.75), Align::Right);
    let first = today - x.d.now.weekday as i64 - 7 * 11;
    let step = 28.6;
    let mut hit = None;
    for i in 0..84i64 {
        let day = first + i;
        if day > today {
            break;
        }
        let (px, py) = (20.0 + (i / 7) as f32 * step, 76.0 + (i % 7) as f32 * 18.6);
        let done = days.contains(&day);
        let k = x.ui.spring(ui::id(("day", day)), done as u8 as f32, 0.3, 0.55);
        x.ui.c.circle(px, py, 3.0 + 4.6 * k, x.ink.fade(0.3).mix(x.accent, k.clamp(0.0, 1.0)));
        if day == today {
            x.ui.c.ring(px, py, 11.0, 2.0, x.accent);
        }
        if x.area(&format!("d{day}"), rect(px - step / 2.0, py - 9.3, step, 18.6)).clicked {
            hit = Some(day);
        }
    }
    if let Some(d) = hit {
        if days.contains(&d) { days.retain(|x| *x != d) } else { days.push(d) }
        days.retain(|x| *x > today - 400);
        x.acts.push(Act::Set("days", days.iter().map(|d| d.to_string()).collect::<Vec<_>>().join(" ")));
    }
    x.next_minute();
}

pub fn focus(x: &mut Cx) {
    let total = x.num("minutes", 25).max(1) as f64 * 60.0;
    let now = x.d.now.epoch_day() as f64 * 86400.0 + x.d.now.seconds() as f64;
    // "until" = when it ends; "left" = what was left when it was stopped.
    let until: Option<f64> = x.opt("until").parse().ok();
    let left = match until {
        Some(u) => (u - now).max(0.0),
        None => x.opt("left").parse().unwrap_or(total).min(total),
    };
    let (cx, cy) = (140.0, 140.0);
    let k = (left / total) as f32;
    for i in 0..60 {
        let t = i as f32 / 60.0;
        let on = x.ui.spring(ui::id(("t", i)), (t < k) as u8 as f32, 0.3, 1.0);
        let a = t * TAU - PI / 2.0;
        let r = 108.0;
        let len = 12.0 + 10.0 * on;
        x.ui.c.line(cx + a.cos() * r, cy + a.sin() * r, cx + a.cos() * (r + len), cy + a.sin() * (r + len), 4.0, x.ink.fade(0.25).mix(x.accent, on));
    }
    let area = x.area("go", rect(cx - 100.0, cy - 100.0, 200.0, 200.0));
    let h = x.ui.on(ui::id("over"), area.hover);
    let s = (left.ceil() as u32).min(total as u32);
    x.put(&format!("{}:{:02}", s / 60, s % 60), rect(40.0, cy - 44.0, 200.0, 76.0), &Font::new(DISPLAY, 60.0, 300).track(-20.0), x.ink, Align::Center);
    let word = if until.is_some() { "Parar" } else if left < total { "Seguir" } else { "Empezar" };
    x.put(word, rect(40.0, cy + 34.0, 200.0, 26.0), &Font::new(DISPLAY, 17.0, 600), x.accent.fade(0.8 + 0.2 * h), Align::Center);
    if area.clicked {
        if until.is_some() {
            x.acts.push(Act::Set("until", String::new()));
            x.acts.push(Act::Set("left", format!("{left:.0}")));
        } else {
            x.acts.push(Act::Set("until", format!("{:.1}", now + left)));
        }
    }
    if left < total && until.is_none() {
        let b = rect(cx - 14.0, cy - 82.0, 28.0, 28.0);
        let a = x.area("reset", b);
        x.ui.c.icon("\u{E72C}", b, 16.0, x.ink.fade(if a.hover { 1.0 } else { 0.6 }));
        if a.clicked {
            x.acts.push(Act::Set("left", String::new()));
        }
    }
    if until.is_some() { x.next_second() } else { x.after(3600.0) }
}

pub fn hello(x: &mut Cx) {
    let h = x.d.now.hour;
    let part = match h {
        6..=12 => "Buenos días",
        13..=20 => "Buenas tardes",
        _ => "Buenas noches",
    };
    let own = x.opt("name").trim().to_owned();
    let name = if own.is_empty() { x.d.pc.user.split(' ').next().unwrap_or("").to_owned() } else { own };
    let comma = if name.is_empty() { "" } else { "," };
    let first = format!("{part}{comma}");
    x.text(&first, 4.0, 0.0, &x.fit(&first, x.face(Font { italic: true, ..Font::new(SERIF, 58.0, 400) }), x.w - 10.0), x.ink, Align::Left);
    let f = x.face(Font::new(SERIF, 104.0, 700).track(-20.0));
    x.text(&name, 2.0, 50.0, &x.fit(&name, f, x.w - 10.0), x.accent, Align::Left);
    x.next_minute();
}

pub fn water(x: &mut Cx) {
    let goal = x.num("goal", 8).clamp(1, 12);
    let today = x.d.now.epoch_day();
    // "20818 5" = the day and how many.
    let (day, had) = x.opt("had").split_once(' ').and_then(|(a, b)| Some((a.parse::<i64>().ok()?, b.parse::<i32>().ok()?))).unwrap_or((0, 0));
    let had = if day == today { had.min(goal) } else { 0 };
    let step = x.w / goal as f32;
    let k = (step / 48.0).min(1.0);
    let mut set = None;
    for i in 0..goal {
        let cx = (i as f32 + 0.5) * step;
        let a = x.area(&format!("g{i}"), rect(cx - step / 2.0, 0.0, step, 76.0));
        let h = x.ui.on(ui::id(("over", i)), a.hover);
        let full = x.ui.spring(ui::id(("full", i)), (i < had) as u8 as f32, 0.45, 0.7).clamp(0.0, 1.05);
        let (w, top, low) = (19.0 * k, 10.0, 70.0);
        let glass = format!("M{} {top}L{} {}Q{} {low} {} {low}L{} {low}Q{} {low} {} {}L{} {top}", cx - w, cx - w * 0.78, low - 7.0, cx - w * 0.76, cx - w * 0.5, cx + w * 0.5, cx + w * 0.76, cx + w * 0.78, low - 7.0, cx + w);
        if let Some(g) = x.ui.c.geometry(&glass) {
            x.ui.c.layer(Some(&g), 1.0);
            let y = low - (low - top - 12.0) * full;
            x.ui.c.fill(rect(cx - 24.0, y, 48.0, 70.0), 0.0, Paint::down(rect(0.0, top, 1.0, low - top), x.accent.mix(Color::WHITE, 0.25), x.accent));
            x.ui.c.unlayer();
        }
        x.ui.c.shape(&glass, 2.4, x.ink.fade(0.7 + 0.3 * h));
        if a.clicked {
            set = Some(if i + 1 == had { i } else { i + 1 });
        }
    }
    if let Some(n) = set {
        x.acts.push(Act::Set("had", format!("{today} {n}")));
    }
    let s = if had >= goal { "Meta cumplida".into() } else { format!("{had} de {goal} vasos") };
    x.text(&s, x.w / 2.0, 88.0, &Font::new(DISPLAY, 18.0, 600), if had >= goal { x.accent } else { x.ink }, Align::Center);
    x.next_minute();
}

// ---------- The PC ----------

pub fn lines(x: &mut Cx) {
    let p = x.d.pc.clone();
    for (i, (name, v, extra)) in [("Procesador", p.cpu, String::new()), ("Memoria", p.ram, format!("{:.1} de {:.0} GB", p.ram_used_gb, p.ram_total_gb)), ("Disco", p.disk, format!("{:.0} GB libres", p.disk_free_gb))].into_iter().enumerate() {
        let y = i as f32 * 64.0;
        let v = x.ui.spring(ui::id(("v", i)), v, 0.5, 1.0);
        x.text(name, 6.0, y, &Font::new(DISPLAY, 20.0, 600), x.ink, Align::Left);
        x.text(&extra, 6.0 + x.ui.c.measure(name, &Font::new(DISPLAY, 20.0, 600), 1e3).0 + 12.0, y + 6.0, &Font::new(DISPLAY, 14.0, 500), x.ink.fade(0.65), Align::Left);
        x.text(&format!("{:.0} %", v * 100.0), x.w - 6.0, y, &Font::new(DISPLAY, 20.0, 300), x.ink, Align::Right);
        let l = rect(6.0, y + 34.0, x.w - 12.0, 3.0);
        x.ui.c.fill(l, 1.5, x.ink.fade(0.22));
        let hot = v > 0.9;
        x.ui.c.fill(rect(l.x, l.y - 1.0, (l.w * v).max(5.0), 5.0), 2.5, if hot { Color::hex(0xFF453A) } else { x.accent });
    }
    x.after(600.0);
}

pub fn graph(x: &mut Cx) {
    let p = x.d.pc.clone();
    let n = p.cpu_log.len().max(2);
    let pts: Vec<(f32, f32)> = p.cpu_log.iter().enumerate().map(|(i, v)| (i as f32 / (n - 1) as f32 * (x.w - 8.0) + 2.0, 172.0 - v.clamp(0.0, 1.0) * 108.0)).collect();
    if pts.len() > 2 {
        x.ui.c.area(&pts, 182.0, Paint::Linear((0.0, 60.0), (0.0, 182.0), vec![(0.0, x.accent.a(0.40)), (1.0, x.accent.a(0.0))]));
        x.ui.c.curve(&pts, 3.0, x.accent);
        let e = pts[pts.len() - 1];
        x.ui.c.circle(e.0, e.1, 5.0, x.ink);
    }
    let v = x.ui.spring(ui::id("v"), p.cpu, 0.5, 1.0);
    x.text(&format!("{:.0}", v * 100.0), 2.0, -22.0, &Font::new(DISPLAY, 72.0, 200).track(-30.0), x.ink, Align::Left);
    let w = x.ui.c.measure(&format!("{:.0}", v * 100.0), &Font::new(DISPLAY, 72.0, 200).track(-30.0), 1e3).0;
    x.text("% del procesador", w + 10.0, 38.0, &Font::new(DISPLAY, 16.0, 500), x.ink.fade(0.75), Align::Left);
    x.after(600.0);
}

pub fn battery(x: &mut Cx) {
    let v = x.d.pc.battery;
    let level = x.ui.spring(ui::id("v"), v.unwrap_or(1.0), 0.6, 1.0);
    let color = if v.is_some_and(|v| v < 0.2) && !x.d.pc.charging { Color::hex(0xFF453A) } else { x.accent };
    let body = rect(8.0, 86.0, 270.0, 62.0);
    x.ui.c.stroke(body, 20.0, 3.0, x.ink);
    x.ui.c.fill(rect(body.right() + 6.0, body.cy() - 12.0, 7.0, 24.0), 3.5, x.ink);
    let i = body.inset(7.0);
    x.ui.c.fill(rect(i.x, i.y, (i.w * level).max(26.0), i.h), 13.0, Paint::across(i, color.mix(Color::WHITE, 0.18), color));
    if x.d.pc.charging {
        x.ui.c.icon("\u{E945}", body, 26.0, Color::WHITE);
    }
    let s = v.map_or("—".into(), |v| format!("{:.0}", v * 100.0));
    let f = Font::new(DISPLAY, 66.0, 300).track(-20.0);
    x.text(&s, 6.0, -16.0, &f, x.ink, Align::Left);
    let w = x.ui.c.measure(&s, &f, 1e3).0;
    let word = match (v, x.d.pc.charging) {
        (None, _) => "Sin batería",
        (_, true) => "% cargando",
        _ => "% de batería",
    };
    x.text(word, w + 14.0, 38.0, &Font::new(DISPLAY, 17.0, 500), x.ink.fade(0.8), Align::Left);
    x.after(600.0);
}

pub fn net(x: &mut Cx) {
    let speed = |k: f32| if k >= 1024.0 { (format!("{:.1}", k / 1024.0), "MB/s") } else { (format!("{k:.0}"), "KB/s") };
    for (i, (g, v)) in [("\u{E74B}", x.d.pc.down_kbs), ("\u{E74A}", x.d.pc.up_kbs)].into_iter().enumerate() {
        let y = i as f32 * 62.0;
        x.ui.c.icon(g, rect(4.0, y + 8.0, 34.0, 44.0), 24.0, if i == 0 { x.accent } else { x.ink.fade(0.8) });
        let (n, u) = speed(v);
        let f = Font::new(DISPLAY, 44.0, 300).track(-20.0);
        x.text(&n, 52.0, y, &f, x.ink, Align::Left);
        let w = x.ui.c.measure(&n, &f, 1e3).0;
        x.text(u, 60.0 + w, y + 26.0, &Font::new(DISPLAY, 16.0, 500), x.ink.fade(0.7), Align::Left);
    }
    x.after(600.0);
}

pub fn power(x: &mut Cx) {
    let step = x.w / 4.0;
    for (i, (g, name, act)) in [("\u{E72E}", "Bloquear", Act::Lock), ("\u{E708}", "Suspender", Act::Sleep), ("\u{E777}", "Reiniciar", Act::Restart), ("\u{E7E8}", "Apagar", Act::Off)].into_iter().enumerate() {
        let r = rect(i as f32 * step, 0.0, step, x.h);
        let a = x.area(name, r);
        let h = x.ui.spring(ui::id(("h", i)), a.hover as u8 as f32, 0.28, 0.7);
        x.ui.c.icon(g, rect(r.x, 6.0 - 5.0 * h, r.w, 44.0), 25.0 + 4.0 * h, x.ink.mix(x.accent, h.clamp(0.0, 1.0)));
        // What closes everything asks for a second click.
        let sure = matches!(act, Act::Restart | Act::Off);
        let asked = ui::id(("asked", i));
        let since = x.ui.time as f32 - x.ui.spring_value(asked).unwrap_or(-9.0);
        let waiting = sure && since < 3.0;
        if waiting {
            x.after(3.05 - since);
        }
        x.text(if waiting { "¿Seguro?" } else { name }, r.cx(), 48.0, &Font::new(DISPLAY, 13.0, 600), if waiting { x.accent } else { x.ink.fade(h.clamp(0.0, 1.0)) }, Align::Center);
        if a.clicked {
            if sure && !waiting {
                let now = x.ui.time as f32;
                x.ui.keep(asked, now);
                x.after(0.0);
            } else {
                x.acts.push(act);
            }
        }
    }
    x.after(60.0);
}

pub fn launcher(x: &mut Cx) {
    let apps: Vec<String> = x.opt("apps").lines().filter(|l| !l.trim().is_empty()).map(|l| l.to_owned()).collect();
    if apps.is_empty() {
        letters(x, |x| {
            x.put("Elige tus programas", x.all(), &Font::new(DISPLAY, 20.0, 600), x.ink.fade(0.85), Align::Center);
        });
        if x.area("empty", x.all()).clicked {
            x.acts.push(Act::Edit);
        }
        return x.after(3600.0);
    }
    let n = apps.len().min(8);
    let step = (x.w / n as f32).min(74.0);
    let x0 = (x.w - step * n as f32) / 2.0;
    for (i, p) in apps.iter().take(n).enumerate() {
        let r = rect(x0 + i as f32 * step, 14.0, step, 74.0);
        let a = x.area(p, r);
        let h = x.ui.spring(ui::id(("h", i)), a.hover as u8 as f32, 0.28, 0.6);
        let k = step * 0.72 * (1.0 + 0.16 * h);
        let b = rect(r.cx() - k / 2.0, 74.0 - k - 4.0 * h, k, k);
        match (x.picture)(p, 0) {
            Some(img) => {
                x.ui.c.shadow_begin();
                x.ui.c.image(&img, b, 1.0);
                x.ui.c.shadow_end(6.0, 5.0, Color::BLACK.a(0.35));
            }
            None => x.ui.c.fill(b, k * 0.24, x.ink.fade(0.18)),
        }
        if a.clicked {
            x.acts.push(Act::Open(p.clone()));
        }
    }
    x.after(3600.0);
}

pub fn search(x: &mut Cx) {
    let a = x.area("go", x.all());
    let h = x.ui.on(ui::id("over"), a.hover);
    x.ui.c.icon("\u{E721}", rect(4.0, 14.0, 34.0, 36.0), 24.0, x.accent);
    let s = x.say("text", "¿Qué buscas?").to_owned();
    x.put(&s, rect(54.0, 8.0, x.w - 60.0, 44.0), &Font::new(DISPLAY, 27.0, 300), x.ink.fade(0.75 + 0.25 * h), Align::Left);
    x.ui.c.fill(rect(4.0, 60.0, x.w - 8.0, 2.0), 1.0, x.ink.fade(0.45));
    x.ui.c.fill(rect(4.0, 59.5, (x.w - 8.0) * h, 3.0), 1.5, x.accent);
    if a.clicked {
        x.acts.push(Act::Search);
    }
    x.after(3600.0);
}

/// A bin of frosted glass; with paper inside when it holds something. The dock uses it too.
pub fn bin(c: &mut Canvas, r: Rect, full: bool, ink: Color) {
    let at = |x: f32, y: f32| (r.x + r.w * x / 100.0, r.y + r.h * y / 100.0);
    let line = ink.mix(Color::hex(0x8A93A3), 0.5);
    if full {
        for (x, y, k, tone) in [(37.0, 21.0, 14.0, 0.96), (58.0, 17.0, 16.0, 1.0), (70.0, 25.0, 11.0, 0.9)] {
            let (x, y) = at(x, y);
            c.circle(x, y, r.w * k / 100.0, Color::WHITE.mix(Color::hex(0xB9C1CE), 1.0 - tone));
        }
    }
    let (a, b, d, e) = (at(17.0, 26.0), at(83.0, 26.0), at(74.0, 95.0), at(26.0, 95.0));
    let k = r.w * 0.08;
    let body = format!("M{} {}L{} {}L{} {}Q{} {} {} {}L{} {}Q{} {} {} {}Z", a.0, a.1, b.0, b.1, d.0 + 0.6, d.1 - k, d.0, d.1, d.0 - k, d.1, e.0 + k, e.1, e.0, e.1, e.0 - 0.6, e.1 - k);
    c.shape(&body, 0.0, Paint::across(r, Color::WHITE.a(0.72), Color::hex(0xC9D2DF).a(0.62)));
    for x in [36.0, 50.0, 64.0] {
        let (p, q) = (at(x, 36.0), at(50.0 + (x - 50.0) * 0.8, 86.0));
        c.line(p.0, p.1, q.0, q.1, r.w * 0.022, line.a(0.5));
    }
    let lid = at(13.0, 22.0);
    c.fill(rect(lid.0, lid.1, r.w * 0.74, r.h * 0.075), r.h * 0.037, Paint::across(r, Color::WHITE, Color::hex(0xB4BECD)));
}

pub fn bin_widget(x: &mut Cx) {
    let a = x.area("bin", x.all());
    let h = x.ui.spring(ui::id("h"), a.hover as u8 as f32, 0.28, 0.6);
    let k = 112.0 * (1.0 + 0.06 * h);
    x.ui.c.shadow_begin();
    bin(&mut x.ui.c, rect(75.0 - k / 2.0, 126.0 - k, k, k), x.d.pc.bin_full, x.ink);
    x.ui.c.shadow_end(9.0, 7.0, Color::BLACK.a(0.35));
    letters(x, |x| {
        x.text(if x.d.pc.bin_full { "Papelera" } else { "Papelera vacía" }, 75.0, 142.0, &Font::new(DISPLAY, 15.0, 600), x.ink, Align::Center);
    });
    if a.clicked {
        x.acts.push(Act::Bin);
    }
    x.after(3600.0);
}
