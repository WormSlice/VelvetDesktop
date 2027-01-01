//! The start menus that are not a sheet of glass: loose pieces, bubbles, blocks, paper, a circle, grey plastic, a
//! console, only words and a strip. Each has its own layout, material and letter.
use super::*;

const SERIF: &str = "Georgia";
const DISPLAY: &str = "Segoe UI Variable Display";
/// Colours of the blocks: all of them carry white letters.
const BLOCKS: [u32; 8] = [0xC8472F, 0x2F6F9F, 0x3C7D54, 0xB87514, 0x8E3550, 0x4B5563, 0x1F7A7A, 0xA65A2E];
/// Column, row, width and height of each block; the clock has its own.
const SLOTS: [(u8, u8, u8, u8); 13] =
    [(0, 0, 2, 2), (2, 0, 1, 1), (3, 0, 1, 1), (2, 1, 2, 1), (4, 1, 1, 1), (5, 1, 1, 1), (0, 2, 1, 1), (1, 2, 1, 1), (2, 2, 2, 2), (4, 2, 2, 1), (0, 3, 2, 1), (4, 3, 1, 1), (5, 3, 1, 1)];
const CLOCK: (u8, u8, u8, u8) = (4, 0, 2, 1);
const UNIT: f32 = 100.0;
const GAP: f32 = 8.0;

/// Bubbles in rows of six and five, like a honeycomb.
fn honeycomb(n: usize) -> Vec<(usize, usize, usize)> {
    let (mut v, mut left, mut row) = (vec![], n, 0);
    while left > 0 {
        let k = left.min(if row % 2 == 0 { 6 } else { 5 });
        v.extend((0..k).map(|i| (row, i, k)));
        (left, row) = (left - k, row + 1);
    }
    v
}

fn today() -> (String, String) {
    let n = world::data().now;
    (format!("{}:{:02}", n.hour, n.minute), format!("{} {} de {}", n.weekday_name(), n.day, n.month_name()))
}

impl Start {
    fn busy(&self) -> bool {
        self.all || self.searching()
    }

    pub(super) fn look_size(&mut self, ui: &mut Ui) -> (f32, f32) {
        let pins = self.pinned.len();
        let small = if self.big { 0.0 } else { 1.0 };
        let (w, h) = match self.theme.design {
            Design::Pieces => {
                let rows = pins.div_ceil(6).clamp(2, 3) as f32;
                let low = if self.recent.is_empty() || self.busy() { 0.0 } else { 12.0 + 24.0 + 48.0 * self.recent.len().min(4).div_ceil(2) as f32 };
                let body = if self.busy() { 420.0 } else { 28.0 + rows * 92.0 };
                (600.0 - 40.0 * small, 54.0 + 12.0 + body + low + 12.0 + 54.0)
            }
            Design::Honey => {
                let rows = honeycomb(pins.min(17) + 1).last().map_or(1, |l| l.0 + 1) as f32;
                (540.0, 54.0 + 18.0 + if self.busy() { 420.0 } else { rows * 78.0 + 8.0 } + 14.0 + 50.0)
            }
            Design::Blocks => (6.0 * UNIT + 5.0 * GAP + 36.0, 36.0 + 44.0 + 12.0 + 4.0 * UNIT + 3.0 * GAP + 8.0 + 44.0),
            Design::Paper => (700.0, 600.0),
            Design::Round => return (600.0, 600.0),
            Design::Retro => (430.0, 560.0),
            Design::Terminal => (660.0, 540.0),
            Design::Words => (600.0, 620.0),
            _ => (1000.0 - 90.0 * small, if self.busy() { 520.0 } else { 232.0 }),
        };
        (w, ui.spring(ui::id("tall"), h, 0.3, 1.0).round())
    }

    /// Everything but the pinned programs: what was found, or the whole list. False when neither is asked for.
    fn list_over(&mut self, ui: &mut Ui, mut b: Rect, ink: Ink) -> bool {
        if self.searching() {
            self.found(ui, b, ink);
            return true;
        }
        if self.all {
            let h = b.cut_top(34.0);
            if self.heading_with(ui, h, "Todas las apps", "Volver", ink) {
                self.all = false;
                self.scroll.to = 0.0;
            }
            self.whole_list(ui, b, ink, false);
        }
        self.all
    }

    fn open_all(&mut self) {
        self.all = true;
        self.scroll.to = 0.0;
    }

    fn icon_size(&self, s: f32) -> f32 {
        if self.big { s } else { (s * 0.84).round() }
    }

    // ---------- Loose glass ----------

    pub(super) fn loose(&mut self, ui: &mut Ui, r: Rect, skin: &Skin) {
        // Every piece shows the same face.
        let skin = match skin {
            Skin::Glass(g) => skin.face(Some(ui.c.glass_face(r, g))),
            s => *s,
        };
        let honey = self.theme.design == Design::Honey;
        let mut b = r;
        let top = b.cut_top(54.0);
        let foot = b.cut_bottom(if honey { 50.0 } else { 54.0 });
        b.cut_top(if honey { 18.0 } else { 12.0 });
        b.cut_bottom(12.0);

        let bar = if honey { rect(top.cx() - 190.0, top.y, 380.0, top.h) } else { rect(top.x, top.y, top.w - 66.0, top.h) };
        let ink = skin.ink(&mut ui.c, bar, 27.0);
        ui.c.icon("\u{E721}", rect(bar.x + 8.0, bar.y, 44.0, bar.h), 17.0, ink.soft());
        self.query_field(ui, rect(bar.x + 54.0, bar.y, bar.w - 74.0, bar.h), "Busca apps, archivos y ajustes", self.font(15.0), ink);
        if !honey {
            let c = rect(top.right() - 54.0, top.y, 54.0, 54.0);
            let i = skin.ink(&mut ui.c, c, 27.0);
            if ui.icon_button(ui::id("every"), c, if self.all { "\u{E72B}" } else { "\u{E71D}" }, 18.0, i).clicked {
                if self.all { self.all = false } else { self.open_all() }
            }
        }

        if self.busy() {
            let i = skin.ink(&mut ui.c, b, self.theme.radius);
            self.list_over(ui, b.inset(14.0), i);
        } else if honey {
            self.honeycomb(ui, b, &skin);
        } else {
            let low = if self.recent.is_empty() { 0.0 } else { 24.0 + 48.0 * self.recent.len().min(4).div_ceil(2) as f32 };
            if low > 0.0 {
                let q = b.cut_bottom(low);
                b.cut_bottom(12.0);
                let i = skin.ink(&mut ui.c, q, 28.0);
                self.recents(ui, q.inset(12.0), 2, i);
            }
            let i = skin.ink(&mut ui.c, b, self.theme.radius);
            let g = b.inset(14.0);
            let v: Vec<App> = self.pinned.iter().take(18).cloned().collect();
            if v.is_empty() {
                ui.c.text("Fija aquí tus apps: clic derecho sobre cualquiera, en Todas.", g, &TEXT, i.soft(), Align::Center, VAlign::Middle);
            }
            let s = self.icon_size(44.0);
            self.grid(ui, g, &v, 6, 92.0, s, i);
        }

        let foot = if honey { rect(foot.cx() - 190.0, foot.y, 380.0, foot.h) } else { foot };
        let i = skin.ink(&mut ui.c, foot, foot.h / 2.0);
        self.footer(ui, foot.pad(12.0, 4.0), i);
    }

    fn honeycomb(&mut self, ui: &mut Ui, b: Rect, skin: &Skin) {
        const D: f32 = 76.0;
        const STEP: f32 = 86.0;
        let v: Vec<App> = self.pinned.iter().take(17).cloned().collect();
        let mut name = None;
        for (n, (row, i, k)) in honeycomb(v.len() + 1).into_iter().enumerate() {
            let x = b.cx() - (k as f32 - 1.0) * STEP / 2.0 + i as f32 * STEP;
            let c = rect(x - D / 2.0, b.y + row as f32 * 78.0, D, D);
            let ink = skin.ink(&mut ui.c, c, D / 2.0);
            let s = self.icon_size(40.0);
            match v.get(n) {
                Some(a) => {
                    let hit = Hit::app(a);
                    let (h, q) = self.spot(ui, c, &hit, ink, D / 2.0);
                    self.picture(ui, q.center(s * (1.0 + 0.10 * h), s * (1.0 + 0.10 * h)), &hit, ink);
                    if h > 0.35 {
                        name = Some((c, a.name.clone(), ((h - 0.35) * 2.0).min(1.0)));
                    }
                }
                None => {
                    if ui.icon_button(ui::id("every"), c, "\u{E71D}", 22.0, ink).clicked {
                        self.open_all();
                    }
                }
            }
        }
        // Its name comes out under the bubble.
        if let Some((c, t, k)) = name {
            let f = Font::ui(12.5).weight(560);
            let w = ui.c.measure(&t, &f, 260.0).0 + 24.0;
            let p = rect((c.cx() - w / 2.0).max(b.x).min(b.right() - w), c.bottom() - 14.0, w, 26.0);
            ui.c.fill(p, 13.0, Color::hex(0x17181C).a(0.94 * k));
            ui.c.text(&t, p, &f, Color::WHITE.a(k), Align::Center, VAlign::Middle);
        }
    }

    // ---------- Papers ----------

    pub(super) fn look(&mut self, ui: &mut Ui, r: Rect, ink: Ink) {
        ui.after(60.0 - world::data().now.second as f32);
        match self.theme.design {
            Design::Blocks => self.blocks(ui, r.inset(18.0), ink),
            Design::Paper => self.paper(ui, r.pad(34.0, 22.0), ink),
            Design::Round => self.circle(ui, r, ink),
            Design::Retro => self.retro(ui, r, ink),
            Design::Terminal => self.terminal(ui, r, ink),
            Design::Words => self.words(ui, r.pad(34.0, 26.0), ink),
            _ => self.strip(ui, r.pad(24.0, 18.0), ink),
        }
    }

    fn blocks(&mut self, ui: &mut Ui, mut b: Rect, ink: Ink) {
        let s = b.cut_top(44.0);
        self.search_box(ui, Rect { w: s.w - 108.0, ..s }, ink, 14.0);
        let every = rect(s.right() - 100.0, s.y, 100.0, s.h);
        if ui.button(ui::id("every"), every, if self.all { "Volver" } else { "Todas" }, "", velvet_gfx::controls::Kind::Plain, ink) {
            if self.all { self.all = false } else { self.open_all() }
        }
        b.cut_top(12.0);
        let foot = b.cut_bottom(44.0);
        self.footer(ui, foot, ink);
        b.cut_bottom(8.0);
        if self.searching() {
            return self.found(ui, b, ink);
        }
        if self.all {
            return self.whole_list(ui, b, ink, false);
        }
        let place = |(c, r, w, h): (u8, u8, u8, u8)| {
            rect(b.x + c as f32 * (UNIT + GAP), b.y + r as f32 * (UNIT + GAP), w as f32 * (UNIT + GAP) - GAP, h as f32 * (UNIT + GAP) - GAP)
        };
        let k = self.theme.radius;
        let (time, day) = today();
        let c = place(CLOCK);
        ui.c.fill(c, k, ink.accent);
        let on = ink.accent.ink();
        ui.c.label(&time, c.x + 16.0, c.y + 8.0, &Font::new(DISPLAY, 40.0, 650), on, Align::Left);
        ui.c.label(&day, c.x + 17.0, c.y + 64.0, &Font::ui(12.5).weight(560), on, Align::Left);
        let white = Ink { text: Color::WHITE, accent: Color::WHITE };
        for (i, at) in SLOTS.into_iter().enumerate() {
            let c = place(at);
            let Some(a) = self.pinned.get(i).cloned() else {
                ui.c.fill(c, k, ink.text.fade(0.05));
                continue;
            };
            ui.c.fill(c, k, Color::hex(BLOCKS[i % BLOCKS.len()]));
            let hit = Hit::app(&a);
            let (_, q) = self.spot(ui, c, &hit, white, k);
            let s = self.icon_size(if at.3 == 2 { 84.0 } else { 40.0 });
            if at.2 == 2 && at.3 == 1 {
                self.picture(ui, rect(q.x + 18.0, q.cy() - s / 2.0, s, s), &hit, white);
                ui.c.text(&a.name, rect(q.x + s + 32.0, q.y, q.w - s - 42.0, q.h), &Font::ui(14.0).weight(600), Color::WHITE, Align::Left, VAlign::Middle);
            } else {
                self.picture(ui, rect(q.cx() - s / 2.0, q.cy() - s / 2.0 - 10.0, s, s), &hit, white);
                ui.c.text(&a.name, rect(q.x + 9.0, q.bottom() - 27.0, q.w - 18.0, 20.0), &Font::ui(if at.3 == 2 { 14.0 } else { 11.5 }).weight(600), Color::WHITE, Align::Left, VAlign::Middle);
            }
        }
    }

    /// An index printed on paper.
    fn paper(&mut self, ui: &mut Ui, mut b: Rect, ink: Ink) {
        let (time, day) = today();
        let h = b.cut_top(52.0);
        ui.c.text(&day, h, &Font::new(SERIF, 27.0, 400), ink.text, Align::Left, VAlign::Middle);
        ui.c.text(&time, h, &Font::new(SERIF, 27.0, 400).italic(), ink.accent, Align::Right, VAlign::Middle);
        ui.c.fill(rect(b.x, b.y + 2.0, b.w, 2.0), 0.0, ink.text);
        ui.c.fill(rect(b.x, b.y + 6.0, b.w, 1.0), 0.0, ink.text);
        b.cut_top(14.0);
        let s = b.cut_top(38.0);
        ui.c.icon("\u{E721}", rect(s.x, s.y, 22.0, s.h), 14.0, ink.accent);
        self.query_field(ui, rect(s.x + 32.0, s.y, s.w - 32.0, s.h), "Buscar en el índice", Font::new(SERIF, 15.0, 400).italic(), ink);
        ui.c.fill(rect(s.x, s.bottom(), s.w, 1.0), 0.0, ink.text.fade(0.25));
        let foot = b.cut_bottom(44.0);
        ui.c.fill(rect(foot.x, foot.y, foot.w, 1.0), 0.0, ink.text.fade(0.25));
        self.footer(ui, foot, ink);
        b.cut_top(12.0);
        b.cut_bottom(8.0);
        if self.list_over(ui, b, ink) {
            return;
        }
        let side = if self.recent.is_empty() { 0.0 } else { 220.0 };
        let mut right = b.cut_right(side);
        if side > 0.0 {
            ui.c.fill(rect(right.x + 6.0, right.y, 1.0, right.h), 0.0, ink.text.fade(0.25));
            right = rect(right.x + 22.0, right.y, right.w - 22.0, right.h);
            let h = right.cut_top(32.0);
            ui.c.text("Lo último", h, &Font::new(SERIF, 16.0, 700), ink.text, Align::Left, VAlign::Middle);
            self.recents(ui, rect(right.x - 10.0, right.y, right.w + 10.0, right.h), 1, ink);
        }
        let h = b.cut_top(32.0);
        ui.c.text("Índice", h, &Font::new(SERIF, 16.0, 700), ink.text, Align::Left, VAlign::Middle);
        if ui.button(ui::id("every"), rect(h.right() - 88.0, h.y + 3.0, 76.0, 26.0), "Completo", "", velvet_gfx::controls::Kind::Plain, ink) {
            self.open_all();
        }
        let n = (b.h / 38.0) as usize;
        for (i, a) in self.pinned.clone().iter().take(n).enumerate() {
            let q = rect(b.x - 8.0, b.y + i as f32 * 38.0, b.w - 4.0, 38.0);
            let (k, q) = self.spot(ui, q, &Hit::app(a), ink, 4.0);
            let f = Font::new(SERIF, 16.0, 400);
            let s = self.icon_size(24.0);
            self.picture(ui, rect(q.x + 8.0, q.cy() - s / 2.0, s, s), &Hit::app(a), ink);
            let w = ui.c.measure(&a.name, &f, q.w - 110.0).0;
            ui.c.text(&a.name, rect(q.x + 42.0, q.y, w + 2.0, q.h), &f, ink.text.mix(ink.accent, k), Align::Left, VAlign::Middle);
            // The dots that lead to its number.
            let mut x = q.x + 52.0 + w;
            while x < q.right() - 42.0 {
                ui.c.circle(x, q.cy() + 5.0, 0.8, ink.text.fade(0.45));
                x += 6.0;
            }
            ui.c.text(&(i + 1).to_string(), rect(q.right() - 40.0, q.y, 30.0, q.h), &f.italic(), ink.accent, Align::Right, VAlign::Middle);
        }
    }

    /// The programs around the clock.
    fn circle(&mut self, ui: &mut Ui, r: Rect, ink: Ink) {
        let (cx, cy) = (r.cx(), r.cy());
        let (time, day) = today();
        ui.c.ring(cx, cy, 288.0, 1.0, ink.text.fade(0.12));
        let foot = rect(cx - 130.0, r.bottom() - 82.0, 260.0, 40.0);
        self.footer(ui, foot, ink);
        if self.busy() {
            let s = rect(cx - 170.0, r.y + 62.0, 340.0, 42.0);
            self.search_box(ui, s, ink, 14.0);
            self.list_over(ui, rect(cx - 205.0, s.bottom() + 12.0, 410.0, 380.0), ink);
            return;
        }
        ui.c.circle(cx, cy, 136.0, ink.text.fade(0.06));
        ui.c.text(&time, rect(cx - 120.0, cy - 92.0, 240.0, 66.0), &Font::new(DISPLAY, 56.0, 300), ink.text, Align::Center, VAlign::Middle);
        ui.c.text(&day, rect(cx - 120.0, cy - 28.0, 240.0, 22.0), &Font::ui(13.0), ink.soft(), Align::Center, VAlign::Middle);
        let s = rect(cx - 102.0, cy + 8.0, 204.0, 38.0);
        ui.c.fill(s, 19.0, ink.text.fade(0.10));
        ui.c.icon("\u{E721}", rect(s.x + 4.0, s.y, 34.0, s.h), 14.0, ink.accent);
        self.query_field(ui, rect(s.x + 40.0, s.y, s.w - 54.0, s.h), "Buscar", self.font(14.0), ink);
        if ui.button(ui::id("every"), rect(cx - 46.0, cy + 60.0, 92.0, 30.0), "Todas", "", velvet_gfx::controls::Kind::Plain, ink) {
            self.open_all();
        }
        // The lower part is for the account and the power.
        let v: Vec<App> = self.pinned.iter().take(11).cloned().collect();
        let span = 284.0f32;
        for (i, a) in v.iter().enumerate() {
            let t = if v.len() > 1 { i as f32 / (v.len() - 1) as f32 - 0.5 } else { 0.0 };
            let (sin, cos) = (t * span).to_radians().sin_cos();
            let c = rect(cx + sin * 212.0 - 46.0, cy - cos * 212.0 - 42.0, 92.0, 84.0);
            let s = self.icon_size(44.0);
            self.tile(ui, c, &Hit::app(a), s, ink);
        }
    }

    /// Grey plastic with raised edges.
    fn retro(&mut self, ui: &mut Ui, r: Rect, ink: Ink) {
        let (light, dark) = (Color::WHITE.a(0.9), Color::BLACK.a(0.45));
        let edge = |ui: &Ui, r: Rect, up: bool| {
            let (a, z) = if up { (light, dark) } else { (dark, light) };
            ui.c.fill(rect(r.x, r.y, r.w, 1.5), 0.0, a);
            ui.c.fill(rect(r.x, r.y, 1.5, r.h), 0.0, a);
            ui.c.fill(rect(r.x, r.bottom() - 1.5, r.w, 1.5), 0.0, z);
            ui.c.fill(rect(r.right() - 1.5, r.y, 1.5, r.h), 0.0, z);
        };
        edge(ui, r, true);
        let mut b = r.inset(5.0);
        let side = b.cut_left(38.0);
        ui.c.fill(side, 0.0, ink.accent);
        ui.c.rotate(-90.0, side.cx(), side.cy());
        ui.c.text("Velvet", rect(side.cx() - side.h / 2.0 + 14.0, side.cy() - 19.0, side.h, 38.0), &self.font(23.0).weight(700), Color::WHITE, Align::Left, VAlign::Middle);
        ui.c.pop();
        b.cut_left(5.0);
        let line = |ui: &Ui, r: Rect| {
            ui.c.fill(rect(r.x + 4.0, r.cy() - 1.0, r.w - 8.0, 1.0), 0.0, dark);
            ui.c.fill(rect(r.x + 4.0, r.cy(), r.w - 8.0, 1.0), 0.0, light);
        };
        let s = b.cut_top(40.0).inset(4.0);
        ui.c.fill(s, 0.0, Color::WHITE);
        edge(ui, s, false);
        self.query_field(ui, s.pad(9.0, 0.0), "Buscar", self.font(13.0), Ink::new(Color::hex(0x111111), ink.accent));
        let foot = b.cut_bottom(46.0);
        self.footer(ui, foot.pad(6.0, 2.0), ink);
        line(ui, b.cut_bottom(8.0));
        if self.list_over(ui, b, ink) {
            return;
        }
        let h = b.cut_bottom(40.0);
        line(ui, b.cut_bottom(8.0));
        let (a, k, q) = ui.pressable(ui::id("every"), h);
        ui.c.fill(q, 0.0, ink.accent.fade(k));
        let c = ink.text.mix(Color::WHITE, k);
        ui.c.icon("\u{E71D}", rect(q.x + 10.0, q.y, 24.0, q.h), 17.0, c);
        ui.c.text("Todos los programas", rect(q.x + 46.0, q.y, q.w - 80.0, q.h), &self.font(13.0), c, Align::Left, VAlign::Middle);
        ui.c.icon("\u{E76C}", rect(q.right() - 28.0, q.y, 20.0, q.h), 10.0, c);
        if a.clicked {
            self.open_all();
        }
        let n = (b.h / 42.0) as usize;
        for (i, a) in self.pinned.clone().iter().take(n).enumerate() {
            self.row(ui, rect(b.x, b.y + i as f32 * 42.0, b.w, 42.0), &Hit::app(a), "", ink);
        }
    }

    fn terminal(&mut self, ui: &mut Ui, r: Rect, ink: Ink) {
        let mut b = r;
        let bar = b.cut_top(36.0);
        ui.c.fill(rect(bar.x, bar.bottom(), bar.w, 1.0), 0.0, ink.accent.fade(0.25));
        let (time, day) = today();
        ui.c.text(&format!("{}@velvet", user::name().to_lowercase().replace(' ', "-")), bar.pad(18.0, 0.0), &self.font(12.5), ink.accent, Align::Left, VAlign::Middle);
        ui.c.text(&format!("{}  {time}", day.to_lowercase()), bar.pad(18.0, 0.0), &self.font(12.5), ink.soft(), Align::Right, VAlign::Middle);
        let mut b = b.pad(18.0, 10.0);
        let s = b.cut_top(40.0);
        ui.c.text(">", rect(s.x, s.y, 20.0, s.h), &self.font(17.0).weight(700), ink.accent, Align::Left, VAlign::Middle);
        self.query_field(ui, rect(s.x + 24.0, s.y, s.w - 24.0, s.h), "abrir ...", self.font(15.0), ink);
        let foot = b.cut_bottom(42.0);
        self.footer(ui, foot, ink);
        b.cut_top(6.0);
        if self.list_over(ui, b, ink) {
            return;
        }
        let h = b.cut_top(30.0);
        ui.c.text("# fijadas", h, &self.font(12.5), ink.faint(), Align::Left, VAlign::Middle);
        if ui.button(ui::id("every"), rect(h.right() - 78.0, h.y + 2.0, 78.0, 26.0), "--todas", "", velvet_gfx::controls::Kind::Ghost, ink) {
            self.open_all();
        }
        let low = if self.recent.is_empty() { 0.0 } else { 30.0 + 30.0 * 3.0 };
        let mut q = b.cut_bottom(low);
        let n = (b.h / 32.0) as usize;
        let w = b.w / 2.0;
        for (i, a) in self.pinned.clone().iter().take(n * 2).enumerate() {
            let c = rect(b.x + (i / n) as f32 * w, b.y + (i % n) as f32 * 32.0, w - 6.0, 30.0);
            self.command(ui, c, &format!("{:02}", i + 1), &Hit::app(a), ink);
        }
        if low > 0.0 {
            ui.c.text("# recientes", q.cut_top(30.0), &self.font(12.5), ink.faint(), Align::Left, VAlign::Middle);
            for (h, _) in self.recent.clone().iter().take(3) {
                let c = q.cut_top(30.0);
                self.command(ui, c, "->", h, ink);
            }
        }
    }

    fn command(&mut self, ui: &mut Ui, r: Rect, mark: &str, hit: &Hit, ink: Ink) {
        let (k, _) = self.spot(ui, r, hit, ink, 0.0);
        ui.c.text(mark, rect(r.x + 8.0, r.y, 30.0, r.h), &self.font(13.0), ink.accent.fade(0.7 + 0.3 * k), Align::Left, VAlign::Middle);
        ui.c.text(&hit.name, rect(r.x + 42.0, r.y, r.w - 48.0, r.h), &self.font(13.5), ink.text.mix(ink.accent, k), Align::Left, VAlign::Middle);
    }

    /// No pictures at all: names, large.
    fn words(&mut self, ui: &mut Ui, mut b: Rect, ink: Ink) {
        let s = b.cut_top(50.0);
        self.query_field(ui, s, "Escribe para buscar", Font::new(DISPLAY, 25.0, 400), ink);
        ui.c.fill(rect(s.x, s.bottom(), s.w, 2.0), 0.0, ink.text);
        let foot = b.cut_bottom(42.0);
        self.footer(ui, foot, ink);
        b.cut_top(18.0);
        b.cut_bottom(8.0);
        if self.list_over(ui, b, ink) {
            return;
        }
        let mut side = b.cut_right(176.0);
        let d = world::data().now;
        ui.c.text(&d.day.to_string(), side.cut_top(104.0), &Font::new(DISPLAY, 104.0, 200).track(-40.0), ink.text, Align::Right, VAlign::Middle);
        ui.c.text(&format!("{}\n{}:{:02}", d.weekday_name(), d.hour, d.minute), side.cut_top(46.0), &Font::ui(14.0).wrap(), ink.soft(), Align::Right, VAlign::Top);
        side.cut_top(16.0);
        for (h, _) in self.recent.clone().iter().take(4) {
            let (k, q) = self.spot(ui, side.cut_top(30.0), h, ink, 0.0);
            ui.c.text(&h.name, q, &Font::ui(12.5), ink.text.fade(0.55 + 0.45 * k), Align::Right, VAlign::Middle);
        }
        let more = b.cut_bottom(34.0);
        if ui.button(ui::id("every"), rect(more.x - 2.0, more.y + 4.0, 76.0, 28.0), "Todas", "", velvet_gfx::controls::Kind::Plain, ink) {
            self.open_all();
        }
        let size = if self.big { 31.0 } else { 25.0 };
        let step = size * 1.42;
        let n = (b.h / step) as usize;
        let list = self.pinned.clone();
        let over = self.at.is_some() || list.iter().take(n).enumerate().any(|(i, _)| ui.mouse.is_some_and(|m| rect(b.x, b.y + i as f32 * step, b.w, step).contains(m.0, m.1)));
        for (i, a) in list.iter().take(n).enumerate() {
            let (k, q) = self.spot(ui, rect(b.x, b.y + i as f32 * step, b.w, step), &Hit::app(a), ink, 0.0);
            // The one under the pointer grows darker; the rest step back.
            let rest = ui.on(ui::id(("rest", i)), over);
            ui.c.text(&a.name, rect(q.x + 10.0 * k, q.y, q.w - 10.0, q.h), &Font::new(DISPLAY, size, if k > 0.5 { 650 } else { 350 }), ink.text.fade((1.0 - 0.55 * rest).max(k)), Align::Left, VAlign::Middle);
        }
    }

    /// Wide and low: the day, then one line of programs.
    fn strip(&mut self, ui: &mut Ui, mut b: Rect, ink: Ink) {
        let (time, day) = today();
        let mut left = b.cut_left(210.0);
        let foot = left.cut_bottom(44.0);
        ui.c.text(&time, left.cut_top(72.0), &Font::new(DISPLAY, 60.0, 600).track(-20.0), ink.text, Align::Left, VAlign::Middle);
        ui.c.text(&day, left.cut_top(24.0), &Font::ui(14.0), ink.accent, Align::Left, VAlign::Middle);
        self.footer(ui, foot, ink);
        b.cut_left(22.0);
        ui.c.fill(rect(b.x, b.y, 1.0, b.h), 0.0, ink.text.fade(0.14));
        b.cut_left(22.0);
        let s = b.cut_top(44.0);
        self.search_box(ui, Rect { w: s.w - 100.0, ..s }, ink, 14.0);
        if ui.button(ui::id("every"), rect(s.right() - 90.0, s.y + 4.0, 90.0, 36.0), if self.all { "Volver" } else { "Todas" }, "", velvet_gfx::controls::Kind::Plain, ink) {
            if self.all { self.all = false } else { self.open_all() }
        }
        b.cut_top(14.0);
        if self.searching() {
            return self.found(ui, b, ink);
        }
        if self.all {
            return self.whole_list(ui, b, ink, false);
        }
        let n = ((b.w / 92.0) as usize).min(self.pinned.len()).max(1);
        let v: Vec<App> = self.pinned.iter().take(n).cloned().collect();
        let s = self.icon_size(58.0);
        self.grid(ui, Rect { w: n as f32 * (b.w / (b.w / 92.0).floor()), ..b }, &v, n, b.h.min(124.0), s, ink);
    }
}

#[test]
fn the_blocks_fill_their_board_without_overlapping() {
    let mut board = [[0u8; 6]; 4];
    for (c, r, w, h) in SLOTS.into_iter().chain([CLOCK]) {
        for y in r..r + h {
            for x in c..c + w {
                board[y as usize][x as usize] += 1;
            }
        }
    }
    assert_eq!(board, [[1; 6]; 4]);
}

#[test]
fn the_honeycomb_holds_them_all() {
    assert_eq!(honeycomb(0).len(), 0);
    assert_eq!(honeycomb(13).iter().map(|h| h.0).max(), Some(2));
    assert_eq!(honeycomb(18).len(), 18);
}
