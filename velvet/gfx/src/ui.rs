//! Immediate-mode interface: the view paints itself every time something changes, and each area it declares answers
//! whether it is hovered, held or clicked. State between frames is only the springs.
use crate::{Canvas, Rect, Spring, rect};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

pub type Id = u64;

pub fn id(v: impl Hash) -> Id {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    v.hash(&mut h);
    h.finish()
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Button {
    Left,
    Right,
    Middle,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Event {
    Move(f32, f32),
    Leave,
    Down(Button),
    Up(Button),
    Double,
    /// Notches, positive = up.
    Wheel(f32),
    /// Virtual key, and whether Ctrl / Shift / Alt are held.
    Key(u16, bool, bool, bool),
    Char(char),
    Focus(bool),
    /// Files dropped on the window.
    Drop(Vec<std::path::PathBuf>),
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Response {
    pub hover: bool,
    /// Pressed with the left button right now (even if the pointer has moved off).
    pub held: bool,
    pub clicked: bool,
    pub right: bool,
    pub middle: bool,
    pub double: bool,
    pub rect: Rect,
}

pub struct Ui {
    pub c: Canvas,
    pub mouse: Option<(f32, f32)>,
    /// Pointer position where the held button went down.
    pub press: (f32, f32),
    pub wheel: f32,
    pub keys: Vec<(u16, bool, bool, bool)>,
    pub typed: Vec<char>,
    pub dropped: Vec<std::path::PathBuf>,
    pub dt: f32,
    pub time: f64,
    pub focus: Option<Id>,
    pub window_focus: bool,
    hits: Vec<(Id, Rect)>,
    old_hits: Vec<(Id, Rect)>,
    active: Option<(Id, Button)>,
    clicks: Vec<(Id, Button)>,
    double: Option<Id>,
    clips: Vec<Rect>,
    springs: HashMap<Id, (Spring, u64)>,
    frame: u64,
    animating: bool,
    /// Seconds until the view wants to be painted again.
    pub wake: Option<f32>,
    /// Boxes outside of which the window lets the mouse through; empty = the whole window.
    pub shapes: Vec<(Rect, f32)>,
    pub hand: bool,
    /// Keeps apart things with the same names: several copies of one view in the same window.
    pub scope: Id,
    /// Where a point of the window falls in what is painted, when all of it is turned or enlarged: x' = ax + by + c.
    pub lens: Option<[f32; 6]>,
    /// What is painted now is only a picture: nothing in it reacts.
    pub quiet: bool,
}

impl Ui {
    pub fn new(c: Canvas) -> Ui {
        Ui {
            c,
            mouse: None,
            press: (0.0, 0.0),
            wheel: 0.0,
            keys: vec![],
            typed: vec![],
            dropped: vec![],
            dt: 0.0,
            time: 0.0,
            focus: None,
            window_focus: false,
            hits: vec![],
            old_hits: vec![],
            active: None,
            clicks: vec![],
            double: None,
            clips: vec![],
            springs: HashMap::new(),
            frame: 0,
            animating: false,
            wake: None,
            shapes: vec![],
            hand: false,
            scope: 0,
            lens: None,
            quiet: false,
        }
    }

    fn at(&self, x: f32, y: f32) -> Option<Id> {
        self.old_hits.iter().rev().find(|(_, r)| r.contains(x, y)).map(|h| h.0)
    }

    pub fn event(&mut self, e: Event) {
        match e {
            Event::Move(x, y) => {
                self.mouse = Some(match self.lens {
                    Some([a, b, c, d, e, f]) => (a * x + b * y + c, d * x + e * y + f),
                    None => (x, y),
                })
            }
            Event::Leave => self.mouse = None,
            Event::Down(b) => {
                let Some((x, y)) = self.mouse else { return };
                self.press = (x, y);
                let hot = self.at(x, y);
                self.active = hot.map(|h| (h, b));
                if hot != self.focus {
                    self.focus = None;
                }
            }
            Event::Up(b) => {
                if let Some((id, was)) = self.active.take()
                    && was == b
                    && self.mouse.and_then(|(x, y)| self.at(x, y)) == Some(id)
                {
                    self.clicks.push((id, b));
                }
            }
            Event::Double => self.double = self.mouse.and_then(|(x, y)| self.at(x, y)),
            Event::Wheel(n) => self.wheel += n,
            Event::Key(k, c, s, a) => self.keys.push((k, c, s, a)),
            Event::Char(c) => self.typed.push(c),
            Event::Focus(f) => {
                self.window_focus = f;
                if !f {
                    self.active = None;
                }
            }
            Event::Drop(f) => self.dropped = f,
        }
    }

    pub fn begin(&mut self, dt: f32) {
        self.dt = dt;
        self.time += dt as f64;
        self.frame += 1;
        self.animating = false;
        self.wake = None;
        self.hand = false;
        self.hits.clear();
        self.clips.clear();
        self.shapes.clear();
    }

    /// Returns whether it needs another frame straight away.
    pub fn end(&mut self) -> bool {
        std::mem::swap(&mut self.hits, &mut self.old_hits);
        let had_click = !self.clicks.is_empty() || self.double.is_some();
        self.clicks.clear();
        self.double = None;
        self.wheel = 0.0;
        self.keys.clear();
        self.typed.clear();
        self.dropped.clear();
        let f = self.frame;
        self.springs.retain(|_, s| s.1 + 240 > f);
        // What a click changed is painted by the next frame.
        self.animating || had_click
    }

    /// The press under way is no longer a click (it became a drag).
    pub fn cancel(&mut self) {
        self.active = None;
        self.clicks.clear();
    }

    /// Asks for another frame.
    pub fn animate(&mut self) {
        self.animating = true;
    }

    /// Asks to be painted again in `s` seconds at most.
    pub fn after(&mut self, s: f32) {
        self.wake = Some(self.wake.map_or(s, |w| w.min(s)));
    }

    pub fn is_animating(&self) -> bool {
        self.animating
    }

    /// Declares an area that reacts to the pointer. Later areas are on top.
    pub fn area(&mut self, id: Id, r: Rect) -> Response {
        if self.quiet {
            return Response { rect: r, ..Default::default() };
        }
        let id = id ^ self.scope;
        let seen = match self.clips.last() {
            Some(c) if !c.intersects(&r) => return Response { rect: r, ..Default::default() },
            Some(c) => {
                let (x, y) = (r.x.max(c.x), r.y.max(c.y));
                rect(x, y, r.right().min(c.right()) - x, r.bottom().min(c.bottom()) - y)
            }
            None => r,
        };
        self.hits.push((id, seen));
        let hot = self.mouse.and_then(|(x, y)| self.at(x, y)) == Some(id);
        let busy = self.active.is_some_and(|a| a.0 != id);
        Response {
            hover: hot && !busy,
            held: self.active == Some((id, Button::Left)),
            clicked: self.clicks.contains(&(id, Button::Left)),
            right: self.clicks.contains(&(id, Button::Right)),
            middle: self.clicks.contains(&(id, Button::Middle)),
            double: self.double == Some(id),
            rect: r,
        }
    }

    pub fn clip(&mut self, r: Rect) {
        let r = match self.clips.last() {
            Some(c) => {
                let (x, y) = (r.x.max(c.x), r.y.max(c.y));
                rect(x, y, (r.right().min(c.right()) - x).max(0.0), (r.bottom().min(c.bottom()) - y).max(0.0))
            }
            None => r,
        };
        self.clips.push(r);
        self.c.clip(r);
    }

    pub fn unclip(&mut self) {
        self.clips.pop();
        self.c.unclip();
    }

    /// A value that follows its target with a spring. The first time it starts at the target.
    pub fn spring(&mut self, id: Id, target: f32, response: f32, damping: f32) -> f32 {
        self.spring_from(id, target, target, response, damping)
    }

    /// Like `spring`, but the first time it starts at `from`.
    pub fn spring_from(&mut self, id: Id, from: f32, target: f32, response: f32, damping: f32) -> f32 {
        let (id, dt, frame) = (id ^ self.scope, self.dt, self.frame);
        let s = self.springs.entry(id).or_insert_with(|| (Spring::new(from), frame));
        s.1 = frame;
        s.0.target = target;
        if s.0.step(dt, response, damping) {
            self.animating = true;
        }
        s.0.value
    }

    /// Quick 0..1 for hovers and switches.
    pub fn on(&mut self, id: Id, on: bool) -> f32 {
        self.spring(id, on as u8 as f32, 0.18, 1.0).clamp(0.0, 1.0)
    }

    /// Where a spring is now.
    pub fn spring_value(&self, id: Id) -> Option<f32> {
        self.springs.get(&(id ^ self.scope)).map(|s| s.0.value)
    }

    /// Remembers a number between frames, without any motion.
    pub fn keep(&mut self, id: Id, v: f32) {
        self.springs.insert(id ^ self.scope, (Spring::new(v), self.frame));
    }

    pub fn forget(&mut self, id: Id) {
        self.springs.remove(&(id ^ self.scope));
    }

    pub fn key(&self, vk: u16) -> bool {
        self.keys.iter().any(|k| k.0 == vk)
    }

    pub fn holding(&self) -> bool {
        self.active.is_some()
    }

    /// Forgets the press in progress (a drag took over).
    pub fn cancel_press(&mut self) {
        self.active = None;
    }

    /// Hovers and presses for previews without a window.
    pub fn fake_mouse(&mut self, x: f32, y: f32) {
        self.mouse = Some((x, y));
    }
}

impl Ui {
    /// Whether a control of the last frame is at that point.
    pub fn busy_at(&self, x: f32, y: f32) -> bool {
        self.at(x, y).is_some()
    }
}

/// Paints a view several times, so its springs settle, and returns the last picture: the way to review it without a
/// window. `behind` is drawn first and is what the glass shows.
pub fn snapshot(gpu: &std::rc::Rc<crate::Gpu>, w: f32, h: f32, scale: f32, behind: &crate::Image, frames: usize, mut paint: impl FnMut(&mut Ui)) -> crate::Result<crate::Image> {
    use crate::{Backdrop, GlassPass};
    let wall = Canvas::offscreen(gpu, w, h, scale, crate::Color::BLACK, |c| c.cover(behind, c.bounds(), 0.0, 1.0))?;
    let pass = std::rc::Rc::new(GlassPass::new(gpu)?);
    let back = std::rc::Rc::new(Backdrop::from_image(gpu, &pass, &wall)?);
    let t = gpu.texture((w * scale).round() as u32, (h * scale).round() as u32, false)?;
    let mut ui = Ui::new(Canvas::new(gpu, scale)?);
    ui.window_focus = true;
    ui.c.backdrop = Some(back);
    for _ in 0..frames.max(1) {
        ui.c.begin(&t, crate::Color::BLACK)?;
        ui.c.image(&wall, rect(0.0, 0.0, w, h), 1.0);
        ui.begin(1.0 / 20.0);
        paint(&mut ui);
        ui.end();
        ui.c.end()?;
    }
    crate::Image::wrap(gpu, t)
}
