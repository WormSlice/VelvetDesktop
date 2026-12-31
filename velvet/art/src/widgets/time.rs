//! Clocks and dates.
use super::Cx;
use crate::{Clock, epoch_day};
use std::f32::consts::{PI, TAU};
use velvet_gfx::canvas::Paint;
use velvet_gfx::{Align, Color, Font, Rect, rect, ui};

const DISPLAY: &str = "Segoe UI Variable Display";
const DIN: &str = "Bahnschrift";
const SERIF: &str = "Sitka Display";

pub fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

fn long_date(c: &Clock) -> String {
    format!("{} de {}", c.day, c.month_name())
}

pub fn tower(x: &mut Cx) {
    let f = x.face(Font::new(DIN, 208.0, 700).stretch(3));
    let c = x.d.now;
    x.text(&format!("{:02}", x.hour()), 4.0, -34.0, &f, x.ink, Align::Left);
    x.text(&format!("{:02}", c.minute), 4.0, 134.0, &f, x.accent, Align::Left);
    // The date climbs along the side.
    let s = format!("{} {}", c.weekday_name(), c.day);
    x.ui.c.translate(222.0, 352.0);
    x.ui.c.rotate(-90.0, 0.0, 0.0);
    x.text(&s.to_uppercase(), 0.0, -12.0, &Font::new(DIN, 21.0, 500).track(220.0), x.ink.fade(0.9), Align::Left);
    x.ui.c.pop();
    x.ui.c.pop();
    x.next_minute();
}

pub fn thin(x: &mut Cx) {
    let f = x.face(Font::new(DISPLAY, 164.0, 200).track(-30.0));
    x.text(&x.clock_text(), x.w / 2.0, -26.0, &f, x.ink, Align::Center);
    let c = x.d.now;
    x.text(&format!("{}, {}", c.weekday_name(), long_date(&c)), x.w / 2.0, 172.0, &Font::new(DISPLAY, 21.0, 400).track(40.0), x.ink.fade(0.85), Align::Center);
    x.next_minute();
}

/// The figures fill up with the seconds of the minute.
pub fn outline(x: &mut Cx) {
    let f = x.face(Font::new(DIN, 206.0, 700).stretch(5));
    let Some((g, w)) = x.ui.c.outline(&x.clock_text(), &f) else { return };
    let k = ((x.w - 20.0) / w).min(1.0);
    let c = x.d.now;
    x.ui.c.translate((x.w - w * k) / 2.0, 186.0);
    x.ui.c.zoom(k, 0.0, 0.0);
    x.ui.c.layer(Some(&g.clone().into()), 1.0);
    let top = -152.0 * (c.second as f32 + 1.0) / 60.0;
    let level = x.ui.spring(ui::id("level"), top, 0.6, 1.0);
    let mut wave = vec![];
    for i in 0..=40 {
        let t = i as f32 / 40.0;
        wave.push((t * w, level + (t * 11.0 + c.second as f32 * 0.8).sin() * 4.0));
    }
    x.ui.c.area(&wave, 4.0, x.accent);
    x.ui.c.unlayer();
    x.ui.c.stroke_geometry(&g, 3.0, x.ink);
    x.ui.c.pop();
    x.ui.c.pop();
    x.next_second();
}

const UNITS: [&str; 30] = [
    "cero", "una", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve", "diez", "once", "doce", "trece", "catorce", "quince", "dieciséis", "diecisiete", "dieciocho", "diecinueve", "veinte", "veintiuno", "veintidós", "veintitrés",
    "veinticuatro", "veinticinco", "veintiséis", "veintisiete", "veintiocho", "veintinueve",
];

/// "Son las", "seis", "y cuarenta y dos".
pub fn time_words(hour: u32, minute: u32) -> [String; 3] {
    let h = (hour + 11) % 12 + 1;
    let m = match minute {
        0 => "en punto".into(),
        15 => "y cuarto".into(),
        30 => "y media".into(),
        1 => "y un minuto".into(),
        m if m < 30 => format!("y {}", UNITS[m as usize]),
        m => {
            let ten = ["treinta", "cuarenta", "cincuenta"][(m / 10 - 3) as usize];
            match m % 10 {
                0 => format!("y {ten}"),
                1 => format!("y {ten} y uno"),
                u => format!("y {ten} y {}", UNITS[u as usize]),
            }
        }
    };
    [if h == 1 { "Es la".into() } else { "Son las".into() }, UNITS[h as usize].into(), m]
}

#[test]
fn the_hour_reads_well() {
    assert_eq!(time_words(18, 42).join(" "), "Son las seis y cuarenta y dos");
    assert_eq!(time_words(1, 15).join(" "), "Es la una y cuarto");
    assert_eq!(time_words(0, 0).join(" "), "Son las doce en punto");
    assert_eq!(time_words(12, 31).join(" "), "Son las doce y treinta y uno");
}

pub fn words(x: &mut Cx) {
    let c = x.d.now;
    let [a, b, d] = time_words(c.hour, c.minute);
    let big = x.face(Font::new(SERIF, 124.0, 400));
    let small = x.face(Font { italic: true, ..Font::new(SERIF, 40.0, 400) });
    x.text(&a, 8.0, 2.0, &small, x.ink.fade(0.85), Align::Left);
    let big = x.fit(&b, big, x.w - 10.0);
    x.text(&b, 2.0, 32.0, &big, x.ink, Align::Left);
    x.text(&d, 8.0, 184.0, &x.fit(&d, small, x.w - 16.0), x.accent, Align::Left);
    x.next_minute();
}

fn polar(cx: f32, cy: f32, r: f32, turn: f32) -> (f32, f32) {
    let a = turn * TAU - PI / 2.0;
    (cx + a.cos() * r, cy + a.sin() * r)
}

pub fn hands(x: &mut Cx) {
    let (cx, cy, c) = (150.0, 150.0, x.d.now);
    let secs = x.on("seconds", true);
    for i in 0..60 {
        let t = i as f32 / 60.0;
        let hour = i % 5 == 0;
        let (a, b) = (polar(cx, cy, if hour { 116.0 } else { 130.0 }, t), polar(cx, cy, 138.0, t));
        x.ui.c.line(a.0, a.1, b.0, b.1, if hour { 3.4 } else { 1.4 }, x.ink.fade(if hour { 0.95 } else { 0.45 }));
    }
    let s = c.second as f32;
    let m = c.minute as f32 + s / 60.0;
    let h = (c.hour % 12) as f32 + m / 60.0;
    let hand = |x: &Cx, t: f32, len: f32, w: f32, color: Color, tail: f32| {
        let (a, b) = (polar(cx, cy, -tail, t), polar(cx, cy, len, t));
        x.ui.c.line(a.0, a.1, b.0, b.1, w, color);
    };
    hand(x, h / 12.0, 66.0, 9.0, x.ink, 0.0);
    hand(x, m / 60.0, 104.0, 6.0, x.ink, 0.0);
    if secs {
        // It does not go back at the top of the minute.
        let t = x.ui.spring(ui::id("s"), (c.epoch_day() % 1000 * 1440 + (c.hour * 60 + c.minute) as i64) as f32 % 4096.0 * 60.0 + s, 0.18, 0.55);
        hand(x, t / 60.0, 118.0, 2.0, x.accent, 24.0);
        x.next_second();
    } else {
        x.next_minute();
    }
    x.ui.c.circle(cx, cy, 7.0, x.accent);
    x.ui.c.circle(cx, cy, 2.6, Color::hex(0x15161A));
}

pub fn orbit(x: &mut Cx) {
    let (cx, cy, c) = (150.0, 150.0, x.d.now);
    let s = c.second as f32 + c.ms as f32 / 1000.0;
    let m = c.minute as f32 + s / 60.0;
    let h = (c.hour % 12) as f32 + m / 60.0;
    for (r, t, w, planet, color) in [(134.0, s / 60.0, 1.5, 6.0, x.accent), (106.0, m / 60.0, 2.0, 10.0, x.ink), (74.0, h / 12.0, 2.5, 15.0, x.accent.mix(x.ink, 0.35))] {
        x.ui.c.ring(cx, cy, r, w, x.ink.fade(0.16));
        // The road already covered fades behind the planet.
        let n = 40;
        for i in 0..n {
            let k = i as f32 / n as f32;
            let from = t - (1.0 - k) * 0.42;
            x.ui.c.arc(cx, cy, r, from * 360.0, 0.42 / n as f32 * 360.0 + 0.4, w * (0.6 + 1.4 * k), color.fade(k * k * 0.9));
        }
        let p = polar(cx, cy, r, t);
        x.ui.c.circle(p.0, p.1, planet, Paint::Radial((p.0 - planet * 0.3, p.1 - planet * 0.4), (planet * 1.5, planet * 1.5), vec![(0.0, color.mix(Color::WHITE, 0.55)), (0.6, color), (1.0, color.mix(Color::BLACK, 0.45))]));
    }
    x.text(&x.clock_text(), cx, cy - 24.0, &Font::new(DISPLAY, 34.0, 600), x.ink, Align::Center);
    x.after(1.0 / 20.0);
}

/// Figures of 5×7 dots, a row per number.
const DIGITS: [[u8; 7]; 10] = [
    [14, 17, 17, 17, 17, 17, 14],
    [4, 12, 4, 4, 4, 4, 14],
    [14, 17, 1, 2, 4, 8, 31],
    [31, 2, 4, 2, 1, 17, 14],
    [2, 6, 10, 18, 31, 2, 2],
    [31, 16, 30, 1, 1, 17, 14],
    [6, 8, 16, 30, 17, 17, 14],
    [31, 1, 2, 4, 8, 8, 8],
    [14, 17, 17, 14, 17, 17, 14],
    [14, 17, 17, 15, 1, 2, 12],
];

pub fn dots(x: &mut Cx) {
    let c = x.d.now;
    let h = x.hour();
    let figs = [h / 10, h % 10, c.minute / 10, c.minute % 10];
    let step = 18.6;
    let mut col = 0;
    for (n, f) in figs.iter().enumerate() {
        for row in 0..7 {
            for k in 0..5 {
                let on = DIGITS[*f as usize][row] >> (4 - k) & 1 == 1 && !(n == 0 && *f == 0);
                let v = x.ui.on(ui::id(("d", n, row, k)), on);
                let (px, py) = (14.0 + (col + k) as f32 * step, 18.0 + row as f32 * step);
                x.ui.c.circle(px, py, 2.6 + 5.0 * v, x.ink.fade(0.16 + 0.84 * v));
            }
        }
        col += 6;
        if n == 1 {
            for row in [2, 4] {
                x.ui.c.circle(14.0 + col as f32 * step, 18.0 + row as f32 * step, 7.6, x.accent.fade(if c.second % 2 == 0 { 1.0 } else { 0.25 }));
            }
            col += 2;
        }
    }
    x.next_second();
}

pub fn flip(x: &mut Cx) {
    let c = x.d.now;
    for (i, now) in [format!("{:02}", x.hour()), format!("{:02}", c.minute)].into_iter().enumerate() {
        let r = rect(8.0 + i as f32 * 216.0, 8.0, 204.0, 196.0);
        let n: f32 = now.parse().unwrap_or(0.0);
        // Goes from one number to the next: the flap falls.
        let t = x.ui.spring(ui::id(("flip", i)), n, 0.55, 1.0);
        let k = if (n - t).abs() > 1.5 { 1.0 } else { 1.0 - (n - t).abs().min(1.0) };
        let max = if i == 0 { 24.0 } else { 60.0 };
        let before = format!("{:02}", (n + max - 1.0) % max);
        x.ui.c.shadow(r, 22.0, 26.0, 12.0, Color::BLACK.a(0.40));
        let up = rect(r.x, r.y, r.w, r.h / 2.0 - 1.0);
        let low = rect(r.x, r.cy() + 1.0, r.w, r.h / 2.0 - 1.0);
        half(x, r, up, &now);
        half(x, r, low, if k < 1.0 { &before } else { &now });
        if k < 1.0 {
            let (part, text, squash) = if k < 0.5 { (up, &before, 1.0 - k * 2.0) } else { (low, &now, k * 2.0 - 1.0) };
            x.ui.c.squash(squash.max(0.02), r.cy());
            half(x, r, part, text);
            x.ui.c.fill(part, 0.0, Color::BLACK.a(0.35 * (1.0 - squash)));
            x.ui.c.pop();
        }
        x.ui.c.fill(rect(r.x, r.cy() - 1.0, r.w, 2.0), 0.0, Color::BLACK.a(0.75));
        for side in [r.x - 2.0, r.right() - 5.0] {
            x.ui.c.fill(rect(side, r.cy() - 11.0, 7.0, 22.0), 2.0, Color::hex(0x2B2C31));
        }
    }
    x.next_minute();
}

fn half(x: &mut Cx, whole: Rect, part: Rect, s: &str) {
    x.ui.c.clip(part);
    let top = part.y < whole.cy() - 2.0;
    x.ui.c.fill(whole, 22.0, Paint::down(part, Color::hex(if top { 0x34353B } else { 0x202126 }), Color::hex(if top { 0x26272C } else { 0x2A2B30 })));
    x.text(s, whole.cx(), whole.y - 22.0, &Font::new(DIN, 196.0, 600).stretch(3), Color::hex(0xF4F1EA), Align::Center);
    x.ui.c.unclip();
}

pub fn ring(x: &mut Cx) {
    let c = x.d.now;
    let (cx, cy) = (160.0, 160.0);
    let s = format!("{} {} de {} de {}  ✦  ", c.weekday_name(), c.day, c.month_name(), c.year).to_uppercase();
    let f = Font::new(DISPLAY, 23.0, 600).track(30.0);
    let lens: Vec<(String, f32)> = s.chars().map(|k| (k.to_string(), x.ui.c.measure(&k.to_string(), &f, 1e3).0)).collect();
    let total: f32 = lens.iter().map(|l| l.1).sum();
    let turn = x.ui.spring(ui::id("turn"), (c.epoch_day() % 10) as f32 * 1440.0 + (c.hour * 60 + c.minute) as f32 * 6.0 + c.second as f32 * 0.1, 0.9, 1.0);
    let mut at = 0.0;
    for (k, w) in &lens {
        let a = (at + w / 2.0) / total * 360.0 + turn % 360.0;
        x.ui.c.rotate(a, cx, cy);
        x.text(k, cx, cy - 148.0, &f, if k == "✦" { x.accent } else { x.ink }, Align::Center);
        x.ui.c.pop();
        at += w;
    }
    let t = x.clock_text();
    let f = x.face(Font::new(DISPLAY, 82.0, 300).track(-20.0));
    x.put(&t, rect(30.0, 90.0, 260.0, 132.0), &f, x.ink, Align::Center);
    x.next_second();
}

pub fn spaced(x: &mut Cx) {
    let c = x.d.now;
    let day = c.weekday_name().to_uppercase();
    let f = x.face(Font::new(DISPLAY, 104.0, 300).track(260.0));
    let f = x.fit(&day, f, x.w - 24.0);
    // The space after the last letter would push it off centre.
    x.text(&day, x.w / 2.0 + f.size * f.track / 2000.0, 52.0 - f.size * 0.62, &f, x.ink, Align::Center);
    let y = 60.0 + f.size * 0.66;
    let s = format!("{}  {}  {}", c.day, c.month_name(), c.year).to_uppercase();
    let g = x.face(Font::new(DISPLAY, 20.0, 500).track(340.0));
    x.text(&s, x.w / 2.0 + 3.0, y, &g, x.ink.fade(0.9), Align::Center);
    x.text(&x.clock_text(), x.w / 2.0 + 3.0, y + 32.0, &g, x.accent, Align::Center);
    x.next_minute();
}

pub fn poster(x: &mut Cx) {
    let c = x.d.now;
    let f = Font::new(DIN, 340.0, 700).stretch(3);
    x.text(&format!("{}", c.day), 190.0, -54.0, &f, x.ink, Align::Center);
    let day = cap(c.weekday_name());
    let g = x.fit(&day, Font::new("Segoe Script", 82.0, 700), 340.0);
    x.ui.c.rotate(-7.0, 190.0, 200.0);
    x.text(&day, 190.0, 200.0 - g.size * 0.78, &g, x.accent, Align::Center);
    x.ui.c.pop();
    x.text(&format!("{} {}", c.month_name(), c.year).to_uppercase(), 190.0, 288.0, &Font::new(DIN, 21.0, 500).track(260.0), x.ink, Align::Center);
    x.next_minute();
}

pub fn script(x: &mut Cx) {
    let c = x.d.now;
    let day = cap(c.weekday_name());
    let f = x.fit(&day, Font::new("Segoe Script", 118.0, 400), 500.0);
    x.text(&day, x.w / 2.0, 92.0 - f.size * 0.86, &f, x.ink, Align::Center);
    x.text(&long_date(&c), x.w / 2.0, 178.0, &Font { italic: true, ..Font::new(SERIF, 30.0, 400) }, x.accent, Align::Center);
    x.next_minute();
}

/// Numbers in kanji up to 99.
fn kanji(n: u32) -> String {
    const D: [&str; 10] = ["", "一", "二", "三", "四", "五", "六", "七", "八", "九"];
    let (t, u) = (n / 10, n % 10);
    format!("{}{}", match t { 0 => String::new(), 1 => "十".into(), t => format!("{}十", D[t as usize]) }, D[u as usize])
}

#[test]
fn kanji_numbers() {
    assert_eq!((kanji(31), kanji(10), kanji(7), kanji(12)), ("三十一".into(), "十".into(), "七".into(), "十二".into()));
}

pub fn tategaki(x: &mut Cx) {
    let c = x.d.now;
    let big = format!("{}月{}日", kanji(c.month), kanji(c.day));
    let n = big.chars().count() as f32;
    let size = (400.0 / n).min(78.0);
    let f = Font::new("Yu Gothic", size, 700);
    for (i, k) in big.chars().enumerate() {
        x.put(&k.to_string(), rect(96.0, 14.0 + i as f32 * size, 100.0, size), &f, x.ink, Align::Center);
    }
    let day = ["月", "火", "水", "木", "金", "土", "日"][c.weekday as usize % 7];
    for (i, k) in [day, "曜", "日"].iter().enumerate() {
        x.put(k, rect(40.0, 18.0 + i as f32 * 36.0, 44.0, 36.0), &Font::new("Yu Gothic", 28.0, 500), x.ink.fade(0.9), Align::Center);
    }
    // Seal with the animal of the year.
    let beast = ["申", "酉", "戌", "亥", "子", "丑", "寅", "卯", "辰", "巳", "午", "未"][c.year.rem_euclid(12) as usize];
    let s = rect(36.0, 142.0, 48.0, 48.0);
    x.ui.c.fill(s, 7.0, x.accent);
    x.ui.c.stroke(s.inset(3.5), 4.0, 1.2, Color::WHITE.a(0.8));
    x.put(beast, s, &Font::new("Yu Gothic", 27.0, 700), Color::WHITE, Align::Center);
    x.next_minute();
}

pub fn month(x: &mut Cx) {
    let c = x.d.now;
    let f = x.face(Font::new(DISPLAY, 34.0, 600));
    x.text(&cap(c.month_name()), 14.0, -6.0, &f, x.ink, Align::Left);
    let w = 41.0;
    for (i, d) in ["L", "M", "X", "J", "V", "S", "D"].iter().enumerate() {
        x.put(d, rect(8.0 + i as f32 * w, 48.0, w, 24.0), &Font::new(DISPLAY, 14.0, 600), x.ink.fade(0.55), Align::Center);
    }
    let first = c.first_weekday();
    for d in 1..=c.month_days() {
        let i = first + d - 1;
        let r = rect(8.0 + (i % 7) as f32 * w, 78.0 + (i / 7) as f32 * 36.0, w, 34.0);
        let today = d == c.day;
        if today {
            x.ui.c.circle(r.cx(), r.cy(), 17.0, x.accent);
        }
        let color = if today { x.accent.ink() } else { x.ink.fade(if d < c.day { 0.5 } else if i % 7 > 4 { 0.72 } else { 1.0 }) };
        x.put(&d.to_string(), r, &x.face(Font::new(DISPLAY, 17.0, if today { 700 } else { 500 })), color, Align::Center);
    }
    x.next_minute();
}

pub fn week(x: &mut Cx) {
    let c = x.d.now;
    let monday = c.epoch_day() - c.weekday as i64;
    let w = x.w / 7.0;
    for i in 0..7 {
        let diff = monday + i - c.epoch_day();
        let (mut d, days) = (c.day as i64 + diff, c.month_days() as i64);
        if d < 1 {
            d += crate::month_days(if c.month == 1 { c.year - 1 } else { c.year }, if c.month == 1 { 12 } else { c.month - 1 }) as i64;
        } else if d > days {
            d -= days;
        }
        let on = i == c.weekday as i64;
        let cx = (i as f32 + 0.5) * w;
        x.text(&Clock::DAYS[i as usize].chars().take(3).collect::<String>(), cx, 8.0, &Font::new(DISPLAY, 16.0, 600), if on { x.accent } else { x.ink.fade(0.6) }, Align::Center);
        x.text(&d.to_string(), cx, 26.0, &x.face(Font::new(DISPLAY, if on { 46.0 } else { 30.0 }, if on { 700 } else { 300 })), x.ink.fade(if on { 1.0 } else { 0.8 }), Align::Center);
    }
    x.next_minute();
}

pub fn year_dots(x: &mut Cx) {
    let c = x.d.now;
    let days = if c.leap() { 366 } else { 365 };
    let now = c.day_of_year();
    let step = 14.4;
    for m in 0..12u32 {
        let y = 14.0 + m as f32 * step;
        for d in 1..=crate::month_days(c.year, m + 1) {
            let past = m + 1 < c.month || (m + 1 == c.month && d < c.day);
            let today = m + 1 == c.month && d == c.day;
            let px = 14.0 + (d - 1) as f32 * step;
            if today {
                x.ui.c.circle(px, y, 9.5, x.accent.fade(0.3));
            }
            x.ui.c.circle(px, y, if today { 6.0 } else { 3.9 }, if today { x.accent } else { x.ink.fade(if past { 0.95 } else { 0.22 }) });
        }
    }
    let left = days - now;
    let s = match left {
        0 => "Último día del año".into(),
        1 => "Queda 1 día".to_string(),
        n => format!("Quedan {n} días"),
    };
    x.text(&s, 8.0, 192.0, &Font::new(DISPLAY, 19.0, 600), x.ink, Align::Left);
    x.text(&c.year.to_string(), 14.0 + 30.0 * step + 6.0, 192.0, &Font::new(DISPLAY, 19.0, 600), x.accent, Align::Right);
    x.next_minute();
}

pub fn progress(x: &mut Cx) {
    let c = x.d.now;
    let day = c.seconds() / 86400.0;
    let year = (c.day_of_year() as f32 - 1.0 + day) / if c.leap() { 366.0 } else { 365.0 };
    let big = Font::new(DISPLAY, 92.0, 300).track(-30.0);
    let s = format!("{:.0}", (year * 100.0).floor());
    let w = x.ui.c.measure(&s, &big, 1e3).0;
    x.text(&s, 6.0, -22.0, &big, x.ink, Align::Left);
    x.text("%", 14.0 + w, 14.0, &Font::new(DISPLAY, 34.0, 300), x.accent, Align::Left);
    x.text("del año", 14.0 + w, 56.0, &Font::new(DISPLAY, 19.0, 500), x.ink.fade(0.8), Align::Left);
    for (i, (name, v)) in [("Día", day), ("Semana", (c.weekday as f32 + day) / 7.0), ("Mes", (c.day as f32 - 1.0 + day) / c.month_days() as f32)].into_iter().enumerate() {
        let y = 112.0 + i as f32 * 36.0;
        x.text(name, 8.0, y, &Font::new(DISPLAY, 16.0, 500), x.ink.fade(0.8), Align::Left);
        x.text(&format!("{:.0} %", v * 100.0), x.w - 10.0, y, &Font::new(DISPLAY, 16.0, 600), x.ink, Align::Right);
        let line = rect(8.0, y + 25.0, x.w - 18.0, 2.0);
        x.ui.c.fill(line, 1.0, x.ink.fade(0.25));
        x.ui.c.fill(rect(line.x, line.y - 0.5, line.w * v, 3.0), 1.5, x.accent);
    }
    x.next_minute();
}

/// "2026-12-31" as days since 1970.
fn parse_day(s: &str) -> Option<i64> {
    let mut p = s.trim().split('-').map(|n| n.parse::<i32>().ok());
    let (y, m, d) = (p.next()??, p.next()??, p.next()??);
    ((1..=12).contains(&m) && d >= 1 && d as u32 <= crate::month_days(y, m as u32)).then(|| epoch_day(y, m as u32, d as u32))
}

#[test]
fn dates_are_checked() {
    assert_eq!(parse_day("1970-01-02"), Some(1));
    assert_eq!((parse_day("2026-02-30"), parse_day("hola"), parse_day("")), (None, None, None));
}

pub fn countdown(x: &mut Cx) {
    let c = x.d.now;
    let to = parse_day(x.opt("date"));
    let what = x.say("title", if to.is_some() { "ese día" } else { "año nuevo" }).to_owned();
    let n = to.unwrap_or_else(|| epoch_day(c.year + 1, 1, 1)) - c.epoch_day();
    let big = x.face(Font::new(DIN, 176.0, 700).stretch(3));
    let small = x.face(Font::new(DISPLAY, 25.0, 500));
    if n == 0 {
        let f = x.fit("Hoy", big, x.w - 20.0);
        x.text("Hoy", 4.0, -28.0, &f, x.accent, Align::Left);
        x.text(&what, 8.0, 180.0, &x.fit(&what, small, x.w - 16.0), x.ink, Align::Left);
    } else {
        let s = n.abs().to_string();
        let f = x.fit(&s, big, x.w - 110.0);
        let w = x.ui.c.measure(&s, &f, 1e4).0;
        x.text(&s, 2.0, 148.0 - f.size, &f, x.ink, Align::Left);
        x.text(if n.abs() == 1 { "día" } else { "días" }, w + 14.0, 122.0, &small, x.accent, Align::Left);
        let t = if n > 0 { format!("para {what}") } else { format!("desde {what}") };
        x.text(&t, 8.0, 180.0, &x.fit(&t, small, x.w - 16.0), x.ink, Align::Left);
    }
    x.next_minute();
}

pub fn moon(x: &mut Cx) {
    let p = x.d.now.moon();
    let (cx, cy, r) = (130.0, 128.0, 104.0);
    let glow = 0.5 - 0.5 * (p * TAU).cos();
    x.ui.c.circle(cx, cy, r * 1.22, Paint::Radial((cx, cy), (r * 1.22, r * 1.22), vec![(0.78, Color::hex(0xFFF6DC).a(0.30 * glow)), (1.0, Color::hex(0xFFF6DC).a(0.0))]));
    x.ui.c.circle(cx, cy, r, Paint::Radial((cx - 26.0, cy - 30.0), (r * 1.35, r * 1.35), vec![(0.0, Color::hex(0xFFFDF4)), (0.6, Color::hex(0xE9E3D2)), (1.0, Color::hex(0xB6AF9F))]));
    // Seas and craters, always in the same place.
    x.ui.c.layer_round(rect(cx - r, cy - r, r * 2.0, r * 2.0), r, 1.0);
    for (dx, dy, k, a) in [(-0.34, -0.36, 0.30, 0.22), (0.10, -0.42, 0.20, 0.20), (0.34, -0.12, 0.24, 0.20), (-0.52, 0.06, 0.26, 0.16), (-0.12, 0.10, 0.18, 0.12), (0.48, 0.30, 0.14, 0.14), (0.05, 0.62, 0.09, 0.12), (-0.30, 0.55, 0.07, 0.14), (0.20, 0.36, 0.06, 0.12)] {
        let (px, py, k) = (cx + dx * r, cy + dy * r, k * r);
        x.ui.c.circle(px, py, k, Paint::Radial((px, py), (k, k), vec![(0.0, Color::hex(0x7F7868).a(a * 1.5)), (0.72, Color::hex(0x7F7868).a(a)), (1.0, Color::hex(0x7F7868).a(0.0))]));
    }
    for (dx, dy, k) in [(0.05, 0.62, 0.05), (-0.30, 0.55, 0.035), (0.62, -0.42, 0.04), (-0.05, -0.76, 0.03)] {
        x.ui.c.circle(cx + dx * r, cy + dy * r, k * r, Color::WHITE.a(0.55));
    }
    // The night side: half a disc and an ellipse that opens or closes it.
    let k = (p * TAU).cos();
    let lit_right = p < 0.5;
    let sweep = !lit_right as u8;
    let rx = (k.abs() * r).max(0.01);
    let inner = ((k > 0.0) != lit_right) as u8;
    let d = format!("M{cx} {} A{r} {r} 0 0 {sweep} {cx} {} A{rx} {r} 0 0 {inner} {cx} {} Z", cy - r, cy + r, cy - r);
    x.ui.c.shape(&d, 0.0, Color::hex(0x0A0D18).a(0.86));
    x.ui.c.unlayer();
    let name = match (p * 8.0 + 0.5) as u32 % 8 {
        0 => "Luna nueva",
        1 => "Luna creciente",
        2 => "Cuarto creciente",
        3 => "Gibosa creciente",
        4 => "Luna llena",
        5 => "Gibosa menguante",
        6 => "Cuarto menguante",
        _ => "Luna menguante",
    };
    x.ui.c.shadow_begin();
    x.text(name, cx, 250.0, &Font { italic: true, ..Font::new(SERIF, 28.0, 400) }, x.ink, Align::Center);
    x.text(&format!("{:.0} % iluminada", glow * 100.0), cx, 288.0, &Font::new(DISPLAY, 14.0, 500), x.ink.fade(0.75), Align::Center);
    let halo = if x.ink.luma() > 0.5 { Color::BLACK.a(0.5) } else { Color::WHITE.a(0.6) };
    x.ui.c.shadow_end(6.0, 1.0, halo);
    x.after(1800.0);
}
