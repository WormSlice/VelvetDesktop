//! The control centres that follow those of other systems, each with its own layout: macOS, GNOME, KDE, Android, Galaxy
//! and iPhone. Also the small panels of a full desktop. Everything is drawn here; no art of theirs is used.
use super::*;
use crate::popup::Entry;
use crate::sys::user;
use velvet_gfx::canvas::Paint;

pub(super) const KDE_TABS: [(&str, &str); 6] = [("\u{E701}", "Redes"), ("\u{E767}", "Sonido"), ("\u{E706}", "Brillo"), ("\u{E8D6}", "Multimedia"), ("\u{E83F}", "Energía"), ("\u{E71D}", "Atajos")];

/// Whether what sounds can be told, and how.
fn song() -> (String, String, bool, f32) {
    world::read(|d| {
        let m = &d.music;
        let at = if m.length > 0.0 { (m.position / m.length) as f32 } else { 0.0 };
        (if m.active { m.title.clone() } else { "Nada sonando".into() }, m.artist.clone(), m.playing, at)
    })
}

fn time() -> (String, String) {
    let c = world::clock();
    (format!("{}:{:02}", c.hour, c.minute), format!("{} {} {}", &c.weekday_name()[..c.weekday_name().char_indices().nth(3).map_or(3, |i| i.0)], c.day, &c.month_name()[..3]))
}

/// The same hue with other saturation and brightness: the tones of Material.
fn tone(c: Color, s: f32, v: f32) -> Color {
    let (h, s0, _) = c.to_hsv();
    Color::from_hsv(h, if s0 < 0.08 { 0.0 } else { s }, v)
}

impl Control {
    /// Without the room of the mixer.
    pub(super) fn look_size(&self, bright: f32) -> (f32, f32) {
        match self.shape {
            Shape::Mac => (320.0, 148.0 + GAP + (66.0 + GAP) * (1.0 + bright) + 66.0 + GAP + 64.0 + GAP + 28.0),
            Shape::Gnome => (372.0, 40.0 + 14.0 + 38.0 * (1.0 + bright) + 12.0 + 4.0 * 62.0 + 74.0),
            Shape::Kde => (472.0, 384.0),
            Shape::Page => (
                304.0,
                40.0 + match self.tab {
                    0 => 2.0 * 52.0 + 8.0 + 3.0 * 38.0,
                    1 => 48.0 + self.mixer_height() + 38.0,
                    _ => 74.0 + 2.0 * 38.0,
                },
            ),
            Shape::Android => (372.0, 58.0 + (52.0 + 12.0) * (1.0 + bright) + 3.0 * 76.0 + 6.0 + 116.0 + 12.0 + 40.0),
            Shape::Galaxy => (360.0, 56.0 + 66.0 + GAP + 186.0 + GAP + 20.0 + 48.0 * (1.0 + bright) + 10.0 * bright + GAP + 78.0),
            _ => (328.0, 30.0 + 5.0 * 70.0 + 4.0 * 16.0),
        }
    }

    pub(super) fn look(&mut self, ui: &mut Ui, b: &mut Rect, ink: Ink, bright: bool) {
        match self.shape {
            Shape::Mac => self.mac(ui, b, ink, bright),
            Shape::Gnome => self.gnome(ui, b, ink, bright),
            Shape::Kde => self.kde(ui, *b, ink),
            Shape::Page => {
                ui.c.text(KDE_TABS[self.tab].1, rect(b.x + 4.0, b.y, b.w, 30.0), &Font::ui(15.0).weight(680), ink.text, Align::Left, VAlign::Middle);
                b.cut_top(40.0);
                if self.tab == 1 {
                    let l = b.cut_bottom(38.0);
                    self.kde_link(ui, 9, l, "Cambiar la salida del sonido", "ms-settings:sound", ink);
                }
                self.page(ui, *b, ink);
            }
            Shape::Android => self.android(ui, b, ink, bright),
            Shape::Galaxy => self.galaxy(ui, b, ink, bright),
            _ => self.iphone(ui, b, ink, bright),
        }
    }

    fn turn(&self, ui: &mut Ui, i: usize, r: Rect) -> (bool, String, f32, f32, Rect) {
        let (on, text) = self.state(TOGGLES[i].act);
        let (a, h, b) = ui.pressable(ui::id(("t", i)), r);
        let lit = ui.on(ui::id(("lit", i)), on);
        if a.clicked {
            self.run(TOGGLES[i].act);
        }
        (on, text, h, lit, b)
    }

    /// The list of ways to turn it off, next to its button.
    fn power(&self, r: Rect) {
        let skin = self.plain;
        window::timer(0, false, move || {
            let Some(w) = popup::window_of("control") else { return };
            let (o, s) = (w.rect(), w.scale());
            let anchor = rect(o.x + r.x * s, o.y + r.y * s, r.w * s, r.h * s);
            let list = user::POWER.iter().map(|(p, g, t)| Entry::item(g, *t, move || user::power(*p))).collect();
            popup::submenu("control", Place { anchor, edge: 1, gap: 6.0 }, skin, list);
        });
    }

    fn mix_button(&mut self, ui: &mut Ui, r: Rect, ink: Ink) {
        if ui.icon_button(ui::id("mix"), r, if self.mixer { "\u{E70E}" } else { "\u{E70D}" }, 11.0, ink).clicked {
            self.mixer = !self.mixer;
        }
    }

    fn charge(&self, ui: &Ui, x: f32, cy: f32, ink: Ink) -> f32 {
        let (b, c) = world::read(|d| (d.pc.battery, d.pc.charging));
        let Some(b) = b else { return 0.0 };
        battery(ui, rect(x, cy - 6.0, 24.0, 12.0), b, c, ink.text);
        ui.c.text(&format!("{:.0} %", b * 100.0), rect(x + 31.0, cy - 12.0, 60.0, 24.0), &Font::ui(12.5).weight(560), ink.text, Align::Left, VAlign::Middle);
        74.0
    }

    /// Two lines of text: what it is and how it is.
    fn lines(&self, ui: &Ui, r: Rect, name: &str, text: &str, c: Color) {
        if text.is_empty() {
            return ui.c.text(name, r, &Font::ui(13.0).weight(600), c, Align::Left, VAlign::Middle);
        }
        ui.c.text(name, rect(r.x, r.cy() - 17.0, r.w, 17.0), &Font::ui(13.0).weight(600), c, Align::Left, VAlign::Middle);
        ui.c.text(text, rect(r.x, r.cy(), r.w, 16.0), &Font::ui(11.5), c.fade(0.72), Align::Left, VAlign::Middle);
    }

    // ---------- macOS ----------

    /// A thin capsule with its white knob.
    fn capsule(&self, ui: &mut Ui, id: Id, r: Rect, v: f32, glyph: &str, ink: Ink) -> Option<f32> {
        let a = ui.area(id, r.inset(-6.0));
        let k = r.h / 2.0;
        let mut out = None;
        if a.held && let Some((x, _)) = ui.mouse {
            out = Some(((x - r.x - k) / (r.w - r.h)).clamp(0.0, 1.0));
        } else if a.hover && ui.wheel != 0.0 {
            out = Some((v + ui.wheel * 0.05).clamp(0.0, 1.0));
        }
        let v = out.unwrap_or(v).clamp(0.0, 1.0);
        let key = ui::id((id, "v"));
        let s = if a.held {
            ui.keep(key, v);
            v
        } else {
            ui.spring(key, v, 0.22, 1.0).clamp(0.0, 1.0)
        };
        ui.c.fill(r, k, ink.text.fade(if ink.on_dark() { 0.14 } else { 0.11 }));
        let x = r.x + k + (r.w - r.h) * s;
        ui.c.fill(rect(r.x, r.y, x - r.x + k, r.h), k, Color::WHITE.a(if ink.on_dark() { 0.92 } else { 1.0 }));
        ui.c.shadow(rect(x - k, r.y, r.h, r.h), k, 4.0, 1.0, Color::BLACK.a(0.28));
        ui.c.circle(x, r.cy(), k, Color::WHITE);
        ui.c.icon(glyph, rect(r.x + 4.0, r.y, r.h, r.h), 12.0, Color::hex(0x6B6D75));
        out
    }

    fn sound(&mut self, ui: &mut Ui, r: Rect, ink: Ink) {
        let (v, muted) = world::read(|d| (d.pc.volume, d.pc.muted));
        if let Some(n) = self.capsule(ui, ui::id("vol"), r, if muted { 0.0 } else { v }, volume_glyph(v, muted), ink) {
            if muted {
                audio::set_mute(false);
            }
            audio::set_volume(n);
        }
    }

    fn light(&mut self, ui: &mut Ui, r: Rect, ink: Ink) {
        let Some(v) = BRIGHT.with(|b| b.get()) else { return };
        if let Some(n) = self.capsule(ui, ui::id("bri"), r, v, "\u{E706}", ink) {
            BRIGHT.with(|b| b.set(Some(n)));
            brightness::set(n);
        }
    }

    fn mac(&mut self, ui: &mut Ui, b: &mut Rect, ink: Ink, bright: bool) {
        const K: f32 = 16.0;
        let top = b.cut_top(148.0);
        let half = (top.w - GAP) / 2.0;
        let l = rect(top.x, top.y, half, top.h);
        let i = self.block(ui, l, K, ink);
        for (n, t) in [0, 1, 2].into_iter().enumerate() {
            let q = rect(l.x + 4.0, l.y + 7.0 + n as f32 * 45.0, l.w - 8.0, 44.0);
            let (_, text, h, lit, q) = self.turn(ui, t, q);
            ui.c.fill(q, 12.0, i.text.fade(0.05 * h));
            let c = rect(q.x + 7.0, q.cy() - 15.0, 30.0, 30.0);
            ui.c.circle(c.cx(), c.cy(), 15.0, i.text.fade(0.13).mix(self.accent, lit));
            ui.c.icon(TOGGLES[t].glyph, c, 14.0, i.text.mix(Color::WHITE, lit));
            self.lines(ui, rect(c.right() + 9.0, q.y, q.right() - c.right() - 12.0, q.h), TOGGLES[t].name, &text, i.text);
        }
        let (rx, h) = (l.right() + GAP, (top.h - GAP) / 2.0);
        let q = rect(rx, top.y, half, h);
        let i = self.block(ui, q, K, ink);
        let (.., over, lit, q) = self.turn(ui, 9, q);
        ui.c.fill(q, K, i.text.fade(0.05 * over));
        let c = rect(q.x + 11.0, q.cy() - 15.0, 30.0, 30.0);
        ui.c.circle(c.cx(), c.cy(), 15.0, i.text.fade(0.13).mix(self.accent, lit));
        ui.c.icon(TOGGLES[9].glyph, c, 14.0, i.text);
        ui.c.text("No molestar", rect(c.right() + 9.0, q.y, q.right() - c.right() - 12.0, q.h), &Font::ui(13.0).weight(600), i.text, Align::Left, VAlign::Middle);
        let w = (half - GAP) / 2.0;
        for (n, t) in [6, 7].into_iter().enumerate() {
            self.mac_tile(ui, t, rect(rx + n as f32 * (w + GAP), top.y + h + GAP, w, h), ink);
        }
        b.cut_top(GAP);

        for what in [bright.then_some("Pantalla"), Some("Sonido")].into_iter().flatten() {
            let q = b.cut_top(66.0);
            let i = self.block(ui, q, K, ink);
            ui.c.text(what, rect(q.x + 13.0, q.y + 7.0, q.w - 60.0, 20.0), &Font::ui(12.5).weight(600), i.text, Align::Left, VAlign::Middle);
            let line = rect(q.x + 12.0, q.y + 32.0, q.w - 24.0, 22.0);
            if what == "Pantalla" {
                self.light(ui, line, i);
            } else {
                self.sound(ui, Rect { w: line.w - 34.0, ..line }, i);
                let m = rect(line.right() - 26.0, line.cy() - 13.0, 26.0, 26.0);
                ui.c.circle(m.cx(), m.cy(), 13.0, i.text.fade(0.10));
                self.mix_button(ui, m, i);
            }
            b.cut_top(GAP);
        }

        let m = b.cut_top(66.0);
        let i = self.block(ui, m, K, ink);
        self.media(ui, m, i, false);
        b.cut_top(GAP);
        let row = b.cut_top(64.0);
        let w = (row.w - 3.0 * GAP) / 4.0;
        for (n, t) in [3, 4, 5, 8].into_iter().enumerate() {
            self.mac_tile(ui, t, rect(row.x + n as f32 * (w + GAP), row.y, w, row.h), ink);
        }
        b.cut_top(GAP);
        let f = b.cut_top(28.0);
        let i = if self.loose.is_some() { self.block(ui, f, 14.0, ink) } else { ink };
        self.charge(ui, f.x + 12.0, f.cy(), i);
        let (a, h, t) = ui.pressable(ui::id("cfg"), rect(f.right() - 74.0, f.y + 2.0, 70.0, f.h - 4.0));
        ui.c.fill(t, 12.0, i.text.fade(0.10 * h));
        ui.c.text("Ajustes…", t, &Font::ui(12.5).weight(520), i.text, Align::Center, VAlign::Middle);
        if a.clicked {
            self.run(Do::Open("ms-settings:"));
        }
    }

    fn mac_tile(&self, ui: &mut Ui, t: usize, r: Rect, ink: Ink) {
        let i = self.block(ui, r, 16.0, ink);
        let (.., h, lit, q) = self.turn(ui, t, r);
        ui.c.fill(q, 16.0, i.text.fade(0.06 * h).mix(self.accent, lit));
        let c = i.text.mix(Color::WHITE, lit);
        let text = match TOGGLES[t].name {
            "Pausar fondo" => "Pausar",
            "Luz nocturna" => "Noche",
            "Accesibilidad" => "Accesos",
            n => n,
        };
        ui.c.icon(TOGGLES[t].glyph, rect(q.x, q.y + 6.0, q.w, q.h - 28.0), 18.0, c);
        ui.c.text(text, rect(q.x + 2.0, q.bottom() - 23.0, q.w - 4.0, 16.0), &Font::ui(10.5).weight(550), c, Align::Center, VAlign::Middle);
    }

    // ---------- GNOME ----------

    fn gnome(&mut self, ui: &mut Ui, b: &mut Rect, ink: Ink, bright: bool) {
        let h = b.cut_top(40.0);
        if world::read(|d| d.pc.battery.is_some()) {
            let p = rect(h.x, h.y, 96.0, h.h);
            ui.c.fill(p, 20.0, ink.text.fade(0.10));
            self.charge(ui, p.x + 14.0, p.cy(), ink);
        }
        let mut x = h.right();
        for (n, g) in ["\u{E7E8}", "\u{E72E}", "\u{E713}", "\u{E722}"].into_iter().enumerate() {
            x -= 40.0;
            let r = rect(x, h.y, 40.0, 40.0);
            x -= 8.0;
            ui.c.circle(r.cx(), r.cy(), 20.0, ink.text.fade(0.10));
            if ui.icon_button(ui::id(("gn", n)), r, g, 15.0, ink).clicked {
                match n {
                    0 => self.power(r),
                    1 => user::power(user::Power::Lock),
                    2 => self.run(Do::Open("ms-settings:")),
                    _ => self.run(Do::Open("ms-screenclip:")),
                }
            }
        }
        b.cut_top(14.0);
        let blue = Ink { accent: self.accent, ..ink };
        let (v, muted) = world::read(|d| (d.pc.volume, d.pc.muted));
        let s = b.cut_top(38.0);
        if ui.icon_button(ui::id("mute"), rect(s.x, s.cy() - 16.0, 32.0, 32.0), volume_glyph(v, muted), 16.0, ink).clicked {
            audio::set_mute(!muted);
        }
        if let Some(n) = ui.slider(ui::id("vol"), rect(s.x + 34.0, s.y, s.w - 70.0, s.h), if muted { 0.0 } else { v }, blue) {
            if muted {
                audio::set_mute(false);
            }
            audio::set_volume(n);
        }
        self.mix_button(ui, rect(s.right() - 32.0, s.cy() - 16.0, 32.0, 32.0), ink);
        if bright {
            let s = b.cut_top(38.0);
            ui.c.icon("\u{E706}", rect(s.x, s.y, 32.0, s.h), 16.0, ink.text);
            let now = BRIGHT.with(|b| b.get()).unwrap_or(0.0);
            if let Some(n) = ui.slider(ui::id("bri"), rect(s.x + 34.0, s.y, s.w - 70.0, s.h), now, blue) {
                BRIGHT.with(|b| b.set(Some(n)));
                brightness::set(n);
            }
        }
        b.cut_top(12.0);
        let w = (b.w - 10.0) / 2.0;
        for (n, t) in [0, 1, 2, 3, 4, 5, 6, 9].into_iter().enumerate() {
            let r = rect(b.x + (n % 2) as f32 * (w + 10.0), b.y + (n / 2) as f32 * 62.0, w, 52.0);
            let (_, text, h, lit, r) = self.turn(ui, t, r);
            ui.c.fill(r, r.h / 2.0, ink.text.fade(0.10 + 0.05 * h).mix(self.accent, lit));
            let c = ink.text.mix(Color::WHITE, lit);
            ui.c.icon(TOGGLES[t].glyph, rect(r.x + 12.0, r.y, 28.0, r.h), 16.0, c);
            self.lines(ui, rect(r.x + 46.0, r.y, r.w - 58.0, r.h), TOGGLES[t].name, &text, c);
        }
        b.cut_top(4.0 * 62.0);
        let m = b.cut_top(74.0);
        ui.c.fill(m, 20.0, ink.text.fade(0.07));
        self.media(ui, m, ink, false);
    }

    // ---------- KDE ----------

    fn kde(&mut self, ui: &mut Ui, b: Rect, ink: Ink) {
        let list = rect(b.x, b.y, 152.0, b.h);
        let sub = |n: usize| match n {
            0 => self.state(Do::Wifi).1,
            1 => world::read(|d| if d.pc.muted { "En silencio".into() } else { format!("{:.0} %", d.pc.volume * 100.0) }),
            2 => BRIGHT.with(|b| b.get()).map_or(String::new(), |v| format!("{:.0} %", v * 100.0)),
            3 => song().0,
            4 => world::read(|d| d.pc.battery.map_or("Enchufado".into(), |b| format!("{:.0} %", b * 100.0))),
            _ => String::new(),
        };
        let about: Vec<String> = (0..6).map(sub).collect();
        for (n, (g, name)) in KDE_TABS.iter().enumerate() {
            let r = rect(list.x, list.y + n as f32 * 50.0, list.w, 46.0);
            let (a, h, r) = ui.pressable(ui::id(("kde", n)), r);
            let on = ui.on(ui::id(("kdeon", n)), n == self.tab);
            ui.c.fill(r, 5.0, ink.text.fade(0.06 * h).mix(self.accent.a(0.28), on));
            ui.c.stroke(r.inset(0.5), 5.0, 1.0, self.accent.fade(0.75 * on.max(h * 0.5)));
            ui.c.icon(g, rect(r.x + 6.0, r.y, 30.0, r.h), 17.0, ink.text);
            self.lines(ui, rect(r.x + 42.0, r.y, r.w - 48.0, r.h), name, &about[n], ink.text);
            if a.clicked {
                self.tab = n;
            }
        }
        let foot = rect(list.x, b.bottom() - 34.0, list.w, 34.0);
        for (n, g) in ["\u{E713}", "\u{E72E}", "\u{E7E8}"].into_iter().enumerate() {
            let r = rect(foot.x + n as f32 * 38.0, foot.y, 34.0, 34.0);
            if ui.icon_button(ui::id(("kf", n)), r, g, 15.0, ink).clicked {
                match n {
                    0 => self.run(Do::Open("ms-settings:")),
                    1 => user::power(user::Power::Lock),
                    _ => self.power(r),
                }
            }
        }
        ui.c.fill(rect(list.right() + 12.0, b.y - 14.0, 1.0, b.h + 28.0), 0.0, ink.text.fade(0.14));
        let mut p = rect(list.right() + 26.0, b.y, b.right() - list.right() - 26.0, b.h);
        let t = p.cut_top(34.0);
        ui.c.text(KDE_TABS[self.tab].1, t, &Font::ui(17.0).weight(600), ink.text, Align::Left, VAlign::Middle);
        ui.c.fill(rect(t.x, t.bottom() + 3.0, t.w, 1.0), 0.0, ink.text.fade(0.14));
        p.cut_top(14.0);
        self.page(ui, p, ink);
    }

    /// What each section has inside.
    fn page(&mut self, ui: &mut Ui, mut p: Rect, ink: Ink) {
        let blue = Ink { accent: self.accent, ..ink };
        match self.tab {
            0 => {
                for t in [0, 1] {
                    let r = p.cut_top(52.0);
                    let (on, text) = self.state(TOGGLES[t].act);
                    ui.c.icon(TOGGLES[t].glyph, rect(r.x, r.y, 30.0, r.h), 18.0, ink.text);
                    self.lines(ui, rect(r.x + 40.0, r.y, r.w - 96.0, r.h), TOGGLES[t].name, &text, ink.text);
                    if ui.switch(ui::id(("ksw", t)), rect(r.x, r.y, r.w, r.h), on, blue) {
                        self.run(TOGGLES[t].act);
                    }
                }
                p.cut_top(8.0);
                for (n, (text, u)) in [("Otras redes", "ms-availablenetworks:"), ("Modo avión", "ms-settings:network-airplanemode"), ("Ajustes de red", "ms-settings:network")].into_iter().enumerate() {
                    self.kde_link(ui, n, p.cut_top(38.0), text, u, ink);
                }
            }
            1 => {
                let (v, muted) = world::read(|d| (d.pc.volume, d.pc.muted));
                let r = p.cut_top(40.0);
                if ui.icon_button(ui::id("mute"), rect(r.x - 2.0, r.y + 4.0, 32.0, 32.0), volume_glyph(v, muted), 17.0, ink).clicked {
                    audio::set_mute(!muted);
                }
                if let Some(n) = ui.slider(ui::id("vol"), rect(r.x + 32.0, r.y, r.w - 84.0, r.h), if muted { 0.0 } else { v }, blue) {
                    if muted {
                        audio::set_mute(false);
                    }
                    audio::set_volume(n);
                }
                ui.c.text(&format!("{:.0} %", v * 100.0), rect(r.right() - 50.0, r.y, 50.0, r.h), &Font::ui(12.5), ink.soft(), Align::Right, VAlign::Middle);
                p.cut_top(8.0);
                self.mixer(ui, p, blue);
            }
            2 => {
                match BRIGHT.with(|b| b.get()) {
                    Some(v) => {
                        let r = p.cut_top(40.0);
                        ui.c.icon("\u{E706}", rect(r.x - 2.0, r.y, 32.0, r.h), 17.0, ink.text);
                        if let Some(n) = ui.slider(ui::id("bri"), rect(r.x + 32.0, r.y, r.w - 84.0, r.h), v, blue) {
                            BRIGHT.with(|b| b.set(Some(n)));
                            brightness::set(n);
                        }
                        ui.c.text(&format!("{:.0} %", v * 100.0), rect(r.right() - 50.0, r.y, 50.0, r.h), &Font::ui(12.5), ink.soft(), Align::Right, VAlign::Middle);
                    }
                    None => ui.c.text("Esta pantalla no deja cambiar su brillo", p.cut_top(40.0), &Font::ui(12.5), ink.soft(), Align::Left, VAlign::Middle),
                }
                p.cut_top(8.0);
                for (n, (text, u)) in [("Luz nocturna", "ms-settings:nightlight"), ("Proyectar", "ms-settings-displays-topology:projection"), ("Ajustes de pantalla", "ms-settings:display")].into_iter().enumerate() {
                    self.kde_link(ui, n, p.cut_top(38.0), text, u, ink);
                }
            }
            3 => {
                let (title, artist, playing, at) = song();
                let c = rect(p.cx() - 74.0, p.y, 148.0, 148.0);
                ui.c.shadow(c, 6.0, 14.0, 4.0, Color::BLACK.a(0.3));
                self.cover(ui, c, 6.0, ink);
                ui.c.text(&title, rect(p.x, c.bottom() + 12.0, p.w, 22.0), &Font::ui(15.0).weight(650), ink.text, Align::Center, VAlign::Middle);
                ui.c.text(&artist, rect(p.x, c.bottom() + 34.0, p.w, 18.0), &Font::ui(12.5), ink.soft(), Align::Center, VAlign::Middle);
                let l = rect(p.x + 10.0, c.bottom() + 64.0, p.w - 20.0, 4.0);
                ui.c.fill(l, 2.0, ink.text.fade(0.15));
                ui.c.fill(Rect { w: l.w * at.clamp(0.0, 1.0), ..l }, 2.0, self.accent);
                crate::start::music_buttons(ui, p.cx() - 64.0, l.y + 14.0, 42.0, playing, ink);
                if playing {
                    ui.after(1.0);
                }
            }
            4 => {
                let (b, c) = world::read(|d| (d.pc.battery, d.pc.charging));
                let r = p.cut_top(74.0);
                match b {
                    Some(b) => {
                        battery(ui, rect(r.x + 2.0, r.cy() - 15.0, 58.0, 30.0), b, c, ink.text);
                        ui.c.text(&format!("{:.0} %", b * 100.0), rect(r.x + 74.0, r.y + 8.0, r.w - 74.0, 34.0), &Font::ui(26.0).weight(600), ink.text, Align::Left, VAlign::Middle);
                        ui.c.text(if c { "Cargando" } else { "Con batería" }, rect(r.x + 74.0, r.y + 42.0, r.w - 74.0, 18.0), &Font::ui(12.5), ink.soft(), Align::Left, VAlign::Middle);
                    }
                    None => ui.c.text("Este equipo va enchufado", r, &Font::ui(13.0), ink.soft(), Align::Left, VAlign::Middle),
                }
                for (n, (text, u)) in [("Ahorro de batería", "ms-settings:batterysaver"), ("Inicio y suspensión", "ms-settings:powersleep")].into_iter().enumerate() {
                    self.kde_link(ui, n, p.cut_top(38.0), text, u, ink);
                }
            }
            _ => {
                let w = (p.w - 2.0 * 8.0) / 3.0;
                for (n, t) in [3, 4, 5, 6, 7, 8, 9, 2].into_iter().enumerate() {
                    let r = rect(p.x + (n % 3) as f32 * (w + 8.0), p.y + (n / 3) as f32 * 92.0, w, 84.0);
                    let (.., h, lit, r) = self.turn(ui, t, r);
                    ui.c.fill(r, 5.0, ink.text.fade(0.07 + 0.05 * h).mix(self.accent.a(0.35), lit));
                    ui.c.stroke(r.inset(0.5), 5.0, 1.0, ink.text.fade(0.10).mix(self.accent, lit.max(h * 0.6)));
                    ui.c.icon(TOGGLES[t].glyph, rect(r.x, r.y + 8.0, r.w, 40.0), 21.0, ink.text);
                    ui.c.text(TOGGLES[t].name, rect(r.x + 3.0, r.bottom() - 30.0, r.w - 6.0, 20.0), &Font::ui(11.5), ink.text, Align::Center, VAlign::Middle);
                }
            }
        }
    }

    fn kde_link(&self, ui: &mut Ui, n: usize, r: Rect, text: &str, to: &'static str, ink: Ink) {
        let (a, h, b) = ui.pressable(ui::id(("kl", self.tab, n)), r);
        ui.c.fill(b, 5.0, ink.text.fade(0.08 * h));
        ui.c.text(text, b.pad(8.0, 0.0), &Font::ui(13.0), ink.text, Align::Left, VAlign::Middle);
        ui.c.icon("\u{E76C}", rect(b.right() - 26.0, b.y, 20.0, b.h), 10.0, ink.soft());
        if a.clicked {
            self.run(Do::Open(to));
        }
    }

    // ---------- Android ----------

    /// The filled part, a gap, its handle and the rest.
    fn pixel_slider(&self, ui: &mut Ui, id: Id, r: Rect, v: f32, glyph: &str, on: (Color, Color), ink: Ink) -> Option<f32> {
        let a = ui.area(id, r);
        let mut out = None;
        if a.held && let Some((x, _)) = ui.mouse {
            out = Some(((x - r.x) / r.w).clamp(0.0, 1.0));
        } else if a.hover && ui.wheel != 0.0 {
            out = Some((v + ui.wheel * 0.05).clamp(0.0, 1.0));
        }
        let v = out.unwrap_or(v);
        let s = ui.spring(ui::id((id, "v")), v, if a.held { 0.05 } else { 0.22 }, 1.0).clamp(0.0, 1.0);
        let push = ui.on(ui::id((id, "in")), a.held);
        let x = r.x + 46.0 + (r.w - 52.0) * s;
        let gap = 6.0;
        ui.c.fill(rect(r.x, r.y, x - gap - r.x, r.h), 16.0, on.0);
        ui.c.fill(rect(x + gap, r.y, (r.right() - x - gap).max(0.0), r.h), 12.0, ink.text.fade(0.13));
        let w = 4.0 - 1.5 * push;
        ui.c.fill(rect(x - w / 2.0, r.y - 3.0, w, r.h + 6.0), 2.0, on.0);
        ui.c.icon(glyph, rect(r.x, r.y, 42.0, r.h), 18.0, on.1);
        out
    }

    fn android(&mut self, ui: &mut Ui, b: &mut Rect, ink: Ink, bright: bool) {
        // The tones of the accent, as Material does.
        let on = if ink.on_dark() { (tone(self.accent, 0.30, 1.0), tone(self.accent, 0.75, 0.24)) } else { (tone(self.accent, 0.62, 0.66), Color::WHITE) };
        let h = b.cut_top(58.0);
        let (t, d) = time();
        ui.c.text(&t, rect(h.x + 4.0, h.y - 4.0, 150.0, 46.0), &Font::ui(34.0).weight(400), ink.text, Align::Left, VAlign::Middle);
        ui.c.text(&d, rect(h.x + 150.0, h.y, h.w - 156.0, 20.0), &Font::ui(13.0).weight(560), ink.text, Align::Right, VAlign::Middle);
        let (bat, _) = world::read(|d| (d.pc.battery, d.pc.charging));
        let under = bat.map_or(self.state(Do::Wifi).1, |b| format!("{} · {:.0} %", self.state(Do::Wifi).1, b * 100.0).replace(" · ", "   "));
        ui.c.text(&under, rect(h.x + 120.0, h.y + 20.0, h.w - 126.0, 18.0), &Font::ui(12.0), ink.soft(), Align::Right, VAlign::Middle);
        if bright {
            let s = b.cut_top(52.0);
            let v = BRIGHT.with(|b| b.get()).unwrap_or(0.0);
            if let Some(n) = self.pixel_slider(ui, ui::id("bri"), s, v, "\u{E706}", on, ink) {
                BRIGHT.with(|b| b.set(Some(n)));
                brightness::set(n);
            }
            b.cut_top(12.0);
        }
        let w = (b.w - 8.0) / 2.0;
        for (n, t) in [0, 1, 2, 3, 4, 7].into_iter().enumerate() {
            let r = rect(b.x + (n % 2) as f32 * (w + 8.0), b.y + (n / 2) as f32 * 76.0, w, 68.0);
            let (_, text, h, lit, r) = self.turn(ui, t, r);
            // Round while it is off, squarer when it is on.
            let k = 34.0 - 14.0 * lit;
            ui.c.fill(r, k, ink.text.fade(0.11 + 0.05 * h).mix(on.0, lit));
            let c = ink.text.mix(on.1, lit);
            ui.c.icon(TOGGLES[t].glyph, rect(r.x + 14.0, r.y, 30.0, r.h), 19.0, c);
            self.lines(ui, rect(r.x + 52.0, r.y, r.w - 62.0, r.h), TOGGLES[t].name, &text, c);
        }
        b.cut_top(3.0 * 76.0 + 4.0);
        let s = b.cut_top(52.0);
        let (v, muted) = world::read(|d| (d.pc.volume, d.pc.muted));
        if let Some(n) = self.pixel_slider(ui, ui::id("vol"), s, if muted { 0.0 } else { v }, volume_glyph(v, muted), on, ink) {
            if muted {
                audio::set_mute(false);
            }
            audio::set_volume(n);
        }
        b.cut_top(14.0);

        // The song, over its own cover.
        let m = b.cut_top(116.0);
        let (title, artist, playing, at) = song();
        let cover = world::read(|d| d.music.cover.clone());
        let (c, strong) = match &cover {
            Some(p) => {
                ui.c.cover(p, m, 28.0, 1.0);
                ui.c.fill(m, 28.0, Paint::across(m, Color::BLACK.a(0.72), Color::BLACK.a(0.30)));
                (Color::WHITE, (Color::WHITE, Color::hex(0x15161A)))
            }
            None => {
                ui.c.fill(m, 28.0, on.0.fade(0.22));
                (ink.text, on)
            }
        };
        ui.c.text(&title, rect(m.x + 20.0, m.y + 20.0, m.w - 110.0, 22.0), &Font::ui(15.0).weight(650), c, Align::Left, VAlign::Middle);
        ui.c.text(&artist, rect(m.x + 20.0, m.y + 42.0, m.w - 110.0, 18.0), &Font::ui(12.5), c.fade(0.75), Align::Left, VAlign::Middle);
        use crate::sys::music::{Cmd, send};
        let p = rect(m.right() - 72.0, m.y + 14.0, 54.0, 54.0);
        let (a, _, q) = ui.pressable(ui::id(("music", 1)), p);
        let round = ui.on(ui::id("playing"), playing);
        ui.c.fill(q, 27.0 - 9.0 * round, strong.0);
        ui.c.icon(if playing { "\u{E769}" } else { "\u{E768}" }, q, 19.0, strong.1);
        if a.clicked {
            send(Cmd::Toggle);
        }
        let mine = Ink { text: c, accent: c };
        for (n, (g, cmd)) in [("\u{E892}", Cmd::Previous), ("\u{E893}", Cmd::Next)].into_iter().enumerate() {
            let x = if n == 0 { m.x + 12.0 } else { m.right() - 50.0 };
            if ui.icon_button(ui::id(("music", n * 2)), rect(x, m.bottom() - 42.0, 32.0, 32.0), g, 14.0, mine).clicked {
                send(cmd);
            }
        }
        let l = rect(m.x + 52.0, m.bottom() - 28.0, m.w - 110.0, 4.0);
        ui.c.fill(l, 2.0, c.fade(0.28));
        ui.c.fill(Rect { w: l.w * at.clamp(0.0, 1.0), ..l }, 2.0, c);
        if playing {
            ui.after(1.0);
        }
        b.cut_top(12.0);

        let f = b.cut_top(40.0);
        self.mix_pill(ui, rect(f.x, f.y, 150.0, f.h), ink);
        for (n, g) in ["\u{E7E8}", "\u{E713}"].into_iter().enumerate() {
            let r = rect(f.right() - 40.0 - n as f32 * 48.0, f.y, 40.0, 40.0);
            ui.c.fill(r, 20.0, if n == 0 { on.0 } else { ink.text.fade(0.11) });
            let i = if n == 0 { Ink { text: on.1, accent: on.1 } } else { ink };
            if ui.icon_button(ui::id(("af", n)), r, g, 16.0, i).clicked {
                if n == 0 { self.power(r) } else { self.run(Do::Open("ms-settings:")) }
            }
        }
    }

    fn mix_pill(&mut self, ui: &mut Ui, r: Rect, ink: Ink) {
        let (a, h, r) = ui.pressable(ui::id("mix"), r);
        ui.c.fill(r, r.h / 2.0, ink.text.fade(0.11 + 0.05 * h));
        ui.c.text("Sonido de las apps", rect(r.x + 14.0, r.y, r.w - 18.0, r.h), &Font::ui(12.5).weight(560), ink.text, Align::Left, VAlign::Middle);
        if a.clicked {
            self.mixer = !self.mixer;
        }
    }

    // ---------- Galaxy ----------

    fn galaxy(&mut self, ui: &mut Ui, b: &mut Rect, ink: Ink, bright: bool) {
        let paper = if ink.on_dark() { Color::WHITE.a(0.09) } else { Color::WHITE.a(0.78) };
        let blue = Ink { accent: self.accent, ..ink };
        let h = b.cut_top(56.0);
        let (t, d) = time();
        let w = ui.c.measure(&t, &Font::ui(32.0).weight(700), 200.0).0;
        ui.c.text(&t, rect(h.x + 6.0, h.y - 4.0, 160.0, 48.0), &Font::ui(32.0).weight(700), ink.text, Align::Left, VAlign::Middle);
        ui.c.text(&d, rect(h.x + w + 18.0, h.y + 6.0, 120.0, 36.0), &Font::ui(13.0).weight(560), ink.soft(), Align::Left, VAlign::Middle);
        for (n, g) in ["\u{E713}", "\u{E7E8}", "\u{E9E9}"].into_iter().enumerate() {
            let r = rect(h.right() - 36.0 - n as f32 * 38.0, h.y + 4.0, 36.0, 36.0);
            if ui.icon_button(ui::id(("gf", n)), r, g, 17.0, ink).clicked {
                match n {
                    0 => self.run(Do::Open("ms-settings:")),
                    1 => self.power(r),
                    _ => self.mixer = !self.mixer,
                }
            }
        }
        let row = b.cut_top(66.0);
        let w = (row.w - GAP) / 2.0;
        for t in [0, 1] {
            let r = rect(row.x + t as f32 * (w + GAP), row.y, w, row.h);
            let (_, text, h, lit, r) = self.turn(ui, t, r);
            ui.c.fill(r, 26.0, paper);
            ui.c.fill(r, 26.0, ink.text.fade(0.05 * h));
            let c = rect(r.x + 12.0, r.cy() - 20.0, 40.0, 40.0);
            ui.c.circle(c.cx(), c.cy(), 20.0, ink.text.fade(0.12).mix(self.accent, lit));
            ui.c.icon(TOGGLES[t].glyph, c, 17.0, ink.text.mix(Color::WHITE, lit));
            self.lines(ui, rect(c.right() + 10.0, r.y, r.right() - c.right() - 18.0, r.h), TOGGLES[t].name, &text, ink.text);
        }
        b.cut_top(GAP);
        let g = b.cut_top(186.0);
        ui.c.fill(g, 28.0, paper);
        let cw = (g.w - 12.0) / 4.0;
        for (n, t) in [2, 3, 4, 5, 6, 7, 8, 9].into_iter().enumerate() {
            let c = rect(g.x + 6.0 + (n % 4) as f32 * cw, g.y + 10.0 + (n / 4) as f32 * 86.0, cw, 82.0);
            let (.., h, lit, q) = self.turn(ui, t, c.center(cw - 4.0, 82.0));
            let o = rect(q.cx() - 24.0, q.y + 4.0, 48.0, 48.0);
            ui.c.circle(o.cx(), o.cy(), 24.0, ink.text.fade(0.10 + 0.05 * h).mix(self.accent, lit));
            ui.c.icon(TOGGLES[t].glyph, o, 19.0, ink.text.mix(Color::WHITE, lit));
            ui.c.text(TOGGLES[t].name, rect(c.x, o.bottom() + 5.0, c.w, 16.0), &Font::ui(11.0).weight(520), ink.text, Align::Center, VAlign::Middle);
        }
        b.cut_top(GAP);
        let s = b.cut_top(20.0 + if bright { 106.0 } else { 48.0 });
        ui.c.fill(s, 28.0, paper);
        let mut i = s.inset(10.0);
        if bright {
            self.brightness(ui, i.cut_top(48.0), blue, false);
            i.cut_top(10.0);
        }
        self.volume(ui, i, blue, false);
        b.cut_top(GAP);
        let m = b.cut_top(78.0);
        ui.c.fill(m, 26.0, paper);
        self.media(ui, m, ink, false);
    }

    // ---------- iPhone ----------

    fn iphone(&mut self, ui: &mut Ui, b: &mut Rect, ink: Ink, bright: bool) {
        const S: f32 = 70.0;
        const G: f32 = 16.0;
        let big = 2.0 * S + G;
        let h = b.cut_top(30.0);
        ui.c.text(&self.state(Do::Wifi).1, rect(h.x + 6.0, h.y - 4.0, 200.0, 24.0), &Font::ui(12.5).weight(600), ink.text, Align::Left, VAlign::Middle);
        self.charge(ui, h.right() - 76.0, h.y + 8.0, ink);
        let (x, y) = (b.x, b.y);
        let at = |cx: f32, cy: f32, w: f32, h: f32| rect(x + cx * (S + G), y + cy * (S + G), w, h);

        let net = at(0.0, 0.0, big, big);
        let i = self.block(ui, net, 38.0, ink);
        for (n, (t, c)) in [(2, 0xFF9F0A), (3, 0x30D158), (0, 0x0A84FF), (1, 0x0A84FF)].into_iter().enumerate() {
            let r = rect(net.x + 15.0 + (n % 2) as f32 * 67.0, net.y + 15.0 + (n / 2) as f32 * 67.0, 59.0, 59.0);
            let (.., h, lit, r) = self.turn(ui, t, r);
            ui.c.fill(r, r.h / 2.0, i.text.fade(0.14 + 0.06 * h).mix(Color::hex(c), lit));
            ui.c.icon(TOGGLES[t].glyph, r, 22.0, i.text.mix(Color::WHITE, lit));
        }
        let m = at(2.0, 0.0, big, big);
        let i = self.block(ui, m, 38.0, ink);
        self.media(ui, m.inset(4.0), i, true);

        for (n, (t, c)) in [(4, 0xFF9F0A), (6, 0x0A84FF)].into_iter().enumerate() {
            self.ios_round(ui, t, at(n as f32, 2.0, S, S), c, ink);
        }
        let f = at(0.0, 3.0, big, S);
        let i = self.block(ui, f, S / 2.0, ink);
        let (.., h, _, f) = self.turn(ui, 9, f);
        ui.c.fill(f, S / 2.0, i.text.fade(0.07 * h));
        let c = rect(f.x + 12.0, f.cy() - 21.0, 42.0, 42.0);
        ui.c.circle(c.cx(), c.cy(), 21.0, i.text.fade(0.14));
        ui.c.icon("\u{E708}", c, 18.0, i.text);
        ui.c.text("No molestar", rect(c.right() + 10.0, f.y, f.right() - c.right() - 16.0, f.h), &Font::ui(13.0).weight(600), i.text, Align::Left, VAlign::Middle);

        let wide = if bright { S } else { big };
        if bright {
            self.brightness(ui, at(2.0, 2.0, S, big), ink, true);
        }
        self.volume(ui, at(if bright { 3.0 } else { 2.0 }, 2.0, wide, big), ink, true);
        for (n, (t, c)) in [(7, 0x98989D), (5, 0xFFD60A), (8, 0x0A84FF)].into_iter().enumerate() {
            self.ios_round(ui, t, at(n as f32, 4.0, S, S), c, ink);
        }
        let r = at(3.0, 4.0, S, S);
        let i = self.block(ui, r, S / 2.0, ink);
        if ui.icon_button(ui::id("mix"), r, "\u{E9E9}", 23.0, i).clicked {
            self.mixer = !self.mixer;
        }
        b.cut_top(5.0 * S + 4.0 * G);
    }

    /// White with its glyph in colour when it is on.
    fn ios_round(&self, ui: &mut Ui, t: usize, r: Rect, c: u32, ink: Ink) {
        let i = self.block(ui, r, r.h / 2.0, ink);
        let (.., h, lit, r) = self.turn(ui, t, r);
        ui.c.fill(r, r.h / 2.0, i.text.fade(0.08 * h).mix(Color::WHITE, lit));
        ui.c.icon(TOGGLES[t].glyph, r, 24.0, i.text.mix(Color::hex(c), lit));
    }
}
