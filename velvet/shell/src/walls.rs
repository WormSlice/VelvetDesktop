//! The wallpapers: one window per monitor behind the icons, fed by contents that several monitors can share.
use crate::desk::Layer;
use crate::monitors::{self, Monitor};
use crate::program::Program;
use crate::world;
use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;
use std::time::Instant;
use velvet_art::scenes;
use velvet_core::adjust::Adjust;
use velvet_core::layout::{self, Entry, Screen};
use velvet_core::library::{Kind, Wallpaper};
use velvet_core::settings::{Settings, arrange, scaler};
use velvet_gfx::video::{Gif, Video};
use velvet_gfx::{Backdrop, GlassPass, Gpu, Image, Rect, Result, Shader, window};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::w;

/// What is shown, wherever it is shown.
enum Media {
    Still(Image),
    Video(Video),
    Gif(Gif),
    Scene { player: scenes::Player, tex: ID3D11Texture2D, due: Instant },
    Program(Program),
}

pub struct Content {
    media: RefCell<Media>,
    pub wallpaper: Wallpaper,
    pub adjust: Cell<Adjust>,
    paused: Cell<bool>,
    /// Goes up with each new frame.
    version: Cell<u64>,
    /// Someone has asked for sound and which level, so it is not set again each time.
    volume: Cell<f32>,
}

impl Content {
    fn open(gpu: &Rc<Gpu>, w: &Wallpaper, size: (u32, u32), area: Rect, layer: Option<&Layer>) -> Result<Content> {
        let max = size.0.max(size.1);
        let media = match w.kind {
            Kind::Scene => {
                let id = w.file.to_string_lossy();
                let s = scenes::find(&id).ok_or_else(|| windows_core::Error::new(E_INVALIDARG, "no existe ese fondo animado"))?;
                let player = scenes::Player::new(gpu, s)?;
                let (sw, sh) = player.size(size.0, size.1);
                Media::Scene { player, tex: gpu.texture(sw, sh, false)?, due: Instant::now() }
            }
            Kind::Video | Kind::VideoStream => Media::Video(Video::open(gpu, &w.file, max, true)?),
            Kind::Gif => Media::Gif(Gif::open(gpu, &w.file)),
            // A little larger than the screen: zoomed-in framings stay sharp.
            Kind::Picture => Media::Still(Image::load(gpu, &w.file, max * 3 / 2)?),
            k if k.is_program() => Media::Program(Program::start(&w.file, w.info.arguments.as_deref().unwrap_or(""), area, layer.copied())?),
            _ => return Err(windows_core::Error::new(E_NOTIMPL, "Los fondos web ya no se usan")),
        };
        let c = Content {
            media: RefCell::new(media),
            wallpaper: w.clone(),
            adjust: Cell::new(Adjust::of(&w.key())),
            paused: Cell::new(false),
            version: Cell::new(0),
            volume: Cell::new(0.0),
        };
        if matches!(*c.media.borrow(), Media::Still(_)) {
            c.version.set(1);
        }
        c.apply_speed();
        Ok(c)
    }

    fn apply_speed(&self) {
        if let Media::Video(v) = &*self.media.borrow() {
            v.set_speed(self.adjust.get().speed);
        }
    }

    /// Moves on. Returns how long it can wait.
    fn tick(&self, mouse: (f32, f32)) -> f32 {
        const LONG: f32 = 60.0;
        let mut m = self.media.borrow_mut();
        // Paused before its first frame: it still has to show something.
        if self.paused.get() && self.version.get() > 0 {
            return LONG;
        }
        let (new, wait) = match &mut *m {
            Media::Still(_) | Media::Program(_) => return LONG,
            Media::Video(v) => (v.tick(), v.wait()),
            Media::Gif(g) => (g.tick(), g.wait()),
            Media::Scene { player, tex, due } => {
                let now = Instant::now();
                let gap = 1.0 / player.scene.fps;
                if now < *due {
                    (false, (*due - now).as_secs_f32())
                } else {
                    let next = *due + std::time::Duration::from_secs_f32(gap);
                    *due = if next < now { now + std::time::Duration::from_secs_f32(gap) } else { next };
                    let mut d = world::data();
                    d.time *= self.adjust.get().speed as f64;
                    (player.draw(tex, &d, mouse).is_ok(), gap)
                }
            }
        };
        if new {
            self.version.set(self.version.get() + 1);
            if self.paused.get()
                && let Media::Video(v) = &*m
            {
                v.play(false);
            }
        }
        wait
    }

    fn tex(&self) -> Option<ID3D11Texture2D> {
        match &*self.media.borrow() {
            Media::Still(i) => Some(i.tex.clone()),
            Media::Video(v) => v.tex.clone(),
            Media::Gif(g) => g.tex.clone(),
            Media::Scene { tex, .. } => Some(tex.clone()),
            Media::Program(_) => None,
        }
    }

    fn pause(&self, on: bool) {
        if self.paused.replace(on) == on {
            return;
        }
        match &*self.media.borrow() {
            Media::Video(v) if !on || self.version.get() > 0 => v.play(!on),
            Media::Program(p) => p.pause(on),
            _ => {}
        }
    }

    fn set_volume(&self, v: f32) {
        let v = v * self.adjust.get().volume;
        if self.volume.replace(v) != v
            && let Media::Video(p) = &*self.media.borrow()
        {
            p.set_volume(v);
        }
    }

    pub fn uses_music(&self) -> bool {
        matches!(&*self.media.borrow(), Media::Scene { player, .. } if player.scene.music) && !self.paused.get()
    }

    fn is_program(&self) -> bool {
        matches!(&*self.media.borrow(), Media::Program(_))
    }
}

/// One monitor.
pub struct Wall {
    pub mon: Monitor,
    hwnd: HWND,
    swap: IDXGISwapChain1,
    /// The finished picture: glass samples it.
    frame: ID3D11Texture2D,
    pub backdrop: Rc<Backdrop>,
    content: RefCell<Option<Rc<Content>>>,
    old: RefCell<Option<ID3D11Texture2D>>,
    change: Cell<Option<(Instant, (f32, f32))>>,
    /// Part of the content this monitor shows, when one wallpaper spans several.
    part: Cell<Rect>,
    seen: Cell<(u64, u64)>,
    blurred: Cell<Instant>,
}

pub struct Walls {
    gpu: Rc<Gpu>,
    pass: Rc<GlassPass>,
    blit: Shader,
    layer: RefCell<Option<Layer>>,
    pub walls: RefCell<Vec<Rc<Wall>>>,
    pub settings: RefCell<Settings>,
    /// Someone shows glass over a moving wallpaper and wants it live.
    pub live_glass: Cell<bool>,
    /// The arrangement and wallpapers of the screensaver, while it shows its own.
    pub instead: RefCell<Option<(i32, Vec<Entry>)>>,
    stale: Cell<u64>,
    /// Called when the picture behind the glass changes.
    on_backdrop: RefCell<Vec<Box<dyn Fn()>>>,
}

thread_local! {
    static WALLS: RefCell<Option<Rc<Walls>>> = const { RefCell::new(None) };
}

pub fn get() -> Option<Rc<Walls>> {
    WALLS.with(|w| w.borrow().clone())
}

/// Glass source of the monitor at that point of the screen.
pub fn backdrop_at(x: f32, y: f32) -> Option<(Rc<Backdrop>, Rect)> {
    let w = get()?;
    let v = w.walls.borrow();
    let m = v.iter().find(|w| w.mon.rect.contains(x, y)).or(v.first())?;
    Some((m.backdrop.clone(), m.mon.rect))
}

/// What the monitor that fills that rectangle shows right now.
pub fn picture_on(mon: &Rect) -> Option<ID3D11Texture2D> {
    get()?.walls.borrow().iter().find(|w| w.mon.rect == *mon).map(|w| w.frame.clone())
}

const FADE: f32 = 0.95;

/// How the shader receives the user's adjustments.
fn tuned(map: [f32; 4], a: &Adjust, change: (f32, f32, (f32, f32))) -> [f32; 16] {
    let (t, aspect, at) = change;
    [map[0], map[1], map[2], map[3], a.brightness, a.contrast, a.saturation, a.hue, t, aspect, at.0, at.1, 0.0, 0.0, 0.0, a.blur * 0.03]
}

/// One wallpaper playing on its own, outside of the desktop: the previews of the app.
pub struct Show {
    gpu: Rc<Gpu>,
    content: Content,
    blit: Shader,
    out: ID3D11Texture2D,
    picture: Image,
    seen: Option<(u64, Adjust, i32)>,
    size: (u32, u32),
}

impl Show {
    pub fn open(gpu: &Rc<Gpu>, w: &Wallpaper, size: (u32, u32)) -> Result<Show> {
        if w.kind.is_program() {
            return Err(windows_core::Error::new(E_NOTIMPL, "un programa solo se muestra en el escritorio"));
        }
        let area = velvet_gfx::rect(0.0, 0.0, size.0 as f32, size.1 as f32);
        let out = gpu.texture(size.0, size.1, false)?;
        Ok(Show { gpu: gpu.clone(), content: Content::open(gpu, w, size, area, None)?, blit: Shader::new(gpu, velvet_gfx::shader!("walls"), 16)?, picture: Image::wrap(gpu, out.clone())?, out, seen: None, size })
    }

    pub fn key(&self) -> String {
        self.content.wallpaper.key()
    }

    /// Moves on. Returns how many seconds it can wait.
    pub fn tick(&mut self, mouse: (f32, f32), a: &Adjust, scaling: i32) -> f32 {
        if self.content.adjust.replace(*a).speed != a.speed {
            self.content.apply_speed();
        }
        let wait = self.content.tick(mouse);
        let now = (self.content.version.get(), *a, scaling);
        if now.0 > 0 && self.seen != Some(now) && let Some(tex) = self.content.tex() {
            let (tw, th) = Gpu::size(&tex);
            let (w, h) = (self.size.0 as f32, self.size.1 as f32);
            let (sx, sy) = framing(if a.scaling >= 0 { a.scaling } else { scaling }, tw as f32 / th as f32, w / h, tw as f32, w);
            let k = tuned([sx, sy, (1.0 - sx) / 2.0, (1.0 - sy) / 2.0], a, (1.0, w / h, (0.5, 0.5)));
            if let (Ok(t), Ok(s)) = (self.gpu.rtv(&self.out), self.gpu.srv(&tex)) {
                self.blit.draw(&t, self.size.0, self.size.1, &k, &[Some(s), None]);
                self.seen = Some(now);
            }
        }
        wait
    }

    /// None until its first frame.
    pub fn image(&self) -> Option<&Image> {
        self.seen.map(|_| &self.picture)
    }
}

impl Walls {
    pub fn start(gpu: &Rc<Gpu>) -> Result<Rc<Walls>> {
        let w = Rc::new(Walls {
            gpu: gpu.clone(),
            pass: Rc::new(GlassPass::new(gpu)?),
            blit: Shader::new(gpu, velvet_gfx::shader!("walls"), 16)?,
            layer: RefCell::new(Layer::find()),
            walls: Default::default(),
            settings: RefCell::new(Settings::load()),
            live_glass: Cell::new(false),
            instead: Default::default(),
            stale: Cell::new(0),
            on_backdrop: Default::default(),
        });
        WALLS.with(|g| *g.borrow_mut() = Some(w.clone()));
        w.rebuild();
        let me = Rc::downgrade(&w);
        window::on_frame(move || me.upgrade().map(|w| w.tick()));
        let me = Rc::downgrade(&w);
        // Explorer restarted or the screens changed: put everything back.
        window::timer(2000, true, move || {
            if let Some(w) = me.upgrade() {
                w.check();
            }
        });
        Ok(w)
    }

    pub fn on_backdrop(&self, f: impl Fn() + 'static) {
        self.on_backdrop.borrow_mut().push(Box::new(f));
    }

    fn check(&self) {
        let gone = match &*self.layer.borrow() {
            Some(l) => !l.alive(),
            None => !crate::desk::DETACHED.load(std::sync::atomic::Ordering::Relaxed),
        };
        let same = |a: &[Rc<Wall>], b: &[Monitor]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.mon.rect == b.rect && a.mon.id == b.id);
        let now = monitors::all();
        if gone && let Some(l) = Layer::find() {
            *self.layer.borrow_mut() = Some(l);
            self.rebuild();
        } else if !now.is_empty() && !same(&self.walls.borrow(), &now) {
            self.rebuild();
        } else if let Some(l) = &*self.layer.borrow() {
            l.order();
        }
    }

    /// Makes the windows again for the monitors there are, and loads what each one shows.
    pub fn rebuild(&self) {
        for w in self.walls.borrow_mut().drain(..) {
            unsafe {
                let _ = DestroyWindow(w.hwnd);
            }
        }
        for m in monitors::all() {
            match self.wall(m) {
                Ok(w) => self.walls.borrow_mut().push(Rc::new(w)),
                Err(e) => crate::log(&format!("ventana del fondo: {e}")),
            }
        }
        self.apply(false);
    }

    fn wall(&self, mon: Monitor) -> Result<Wall> {
        unsafe {
            let module: HINSTANCE = GetModuleHandleW(None)?.into();
            let wc = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: module, lpszClassName: w!("VelvetWallpaper"), ..Default::default() };
            RegisterClassW(&wc);
            let r = mon.rect;
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_NOREDIRECTIONBITMAP,
                w!("VelvetWallpaper"),
                w!("Velvet"),
                WS_POPUP | WS_DISABLED,
                r.x as i32,
                r.y as i32,
                r.w as i32,
                r.h as i32,
                None,
                None,
                Some(module),
                None,
            )?;
            let (w, h) = (r.w as u32, r.h as u32);
            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: w,
                Height: h,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 2,
                Scaling: DXGI_SCALING_NONE,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                ..Default::default()
            };
            let dxgi: IDXGIFactory2 = self.gpu.dxgi.GetAdapter()?.GetParent()?;
            let swap = dxgi.CreateSwapChainForHwnd(&self.gpu.device, hwnd, &desc, None, None)?;
            let _ = dxgi.MakeWindowAssociation(hwnd, DXGI_MWA_NO_WINDOW_CHANGES);
            let frame = self.gpu.texture(w, h, false)?;
            let backdrop = Rc::new(Backdrop::new(&self.gpu, &self.pass, &frame)?);
            Ok(Wall {
                mon,
                hwnd,
                swap,
                frame,
                backdrop,
                content: Default::default(),
                old: Default::default(),
                change: Default::default(),
                part: Cell::new(velvet_gfx::rect(0.0, 0.0, 1.0, 1.0)),
                seen: Default::default(),
                blurred: Cell::new(Instant::now()),
            })
        }
    }

    /// Reads the layout and shows it. `animate` = the user just chose it.
    pub fn apply(&self, animate: bool) {
        let mut s = self.settings.borrow().clone();
        let mut list = layout::load();
        if let Some((a, l)) = &*self.instead.borrow() {
            (s.arrangement, list) = (*a, l.clone());
        } else if animate {
            window::timer(3000, false, crate::saver::pictures);
        }
        let walls = self.walls.borrow().clone();
        let open = |e: Option<&Entry>| -> Wallpaper { e.and_then(|e| resolve(&e.wallpaper)).unwrap_or_else(default_wallpaper) };
        let find = |m: &Monitor| layout::find(&list, &m.id, &m.name, m.primary);
        // One content for everybody, or one each.
        let shared = s.arrangement != arrange::PER;
        let all = walls.iter().skip(1).fold(walls.first().map(|w| w.mon.rect).unwrap_or_default(), |a, w| a.union(&w.mon.rect));
        let mut common: Option<Rc<Content>> = None;
        for w in &walls {
            let r = w.mon.rect;
            let want = if shared { open(walls.first().and_then(|p| find(&p.mon)).or(list.first())) } else { open(find(&w.mon)) };
            let span = s.arrangement == arrange::SPAN;
            w.part.set(if span {
                velvet_gfx::rect((r.x - all.x) / all.w, (r.y - all.y) / all.h, r.w / all.w, r.h / all.h)
            } else {
                velvet_gfx::rect(0.0, 0.0, 1.0, 1.0)
            });
            let had = w.content.borrow().clone();
            if let Some(h) = &had
                && h.wallpaper.key() == want.key()
                && common.as_ref().is_none_or(|c| Rc::ptr_eq(c, h))
            {
                h.adjust.set(Adjust::of(&want.key()));
                h.apply_speed();
                h.volume.set(-1.0);
                if shared {
                    common = Some(h.clone());
                }
                w.seen.set((0, 0));
                continue;
            }
            let content = match &common {
                Some(c) => Some(c.clone()),
                None => {
                    let area = if span { all } else { r };
                    let made = Content::open(&self.gpu, &want, (area.w as u32, area.h as u32), area, self.layer.borrow().as_ref());
                    match made {
                        Ok(c) => Some(Rc::new(c)),
                        Err(e) => {
                            crate::log(&format!("{}: {}", want.title, e.message()));
                            None
                        }
                    }
                }
            };
            let Some(content) = content else { continue };
            if shared {
                common = Some(content.clone());
            }
            if animate && had.is_some() {
                let old = self.gpu.texture(r.w as u32, r.h as u32, false).ok();
                if let Some(o) = &old {
                    unsafe { self.gpu.ctx.CopyResource(o, &w.frame) };
                }
                *w.old.borrow_mut() = old;
                w.change.set(Some((Instant::now(), pointer(&r))));
            }
            *w.content.borrow_mut() = Some(content);
            w.seen.set((0, 0));
        }
        self.stale.set(self.stale.get() + 1);
        crate::rules::check();
    }

    /// Chooses a wallpaper for one monitor (or for all), saves it and shows it.
    pub fn set(&self, wallpaper: &str, monitor: Option<&str>) {
        let mut list = layout::load();
        let walls = self.walls.borrow().clone();
        let shared = self.settings.borrow().arrangement != arrange::PER;
        for (i, w) in walls.iter().enumerate() {
            if !shared && monitor.is_some_and(|m| m != w.mon.id && m != w.mon.name) {
                continue;
            }
            let screen = Screen {
                device_id: w.mon.id.clone(),
                device_name: w.mon.name.clone(),
                index: i as i32 + 1,
                is_primary: w.mon.primary,
                ..Default::default()
            };
            match list.iter_mut().find(|e| e.screen.device_id == w.mon.id) {
                Some(e) => e.wallpaper = wallpaper.into(),
                None => list.push(Entry { screen, wallpaper: wallpaper.into() }),
            }
        }
        layout::save(&list);
        self.apply(true);
    }

    pub fn reload_settings(&self) {
        *self.settings.borrow_mut() = Settings::load();
        self.apply(false);
    }

    /// Pauses or plays the monitors for which `f` says so, and sets their volume.
    pub fn control(&self, f: impl Fn(&Monitor) -> (bool, f32)) {
        let walls = self.walls.borrow().clone();
        for w in &walls {
            if let Some(c) = &*w.content.borrow() {
                // Shared by several: it plays while any of them needs it, and sounds as the loudest asks.
                let sharing = walls.iter().filter(|o| o.content.borrow().as_ref().is_some_and(|x| Rc::ptr_eq(x, c)));
                let (pause, vol) = sharing.map(|o| f(&o.mon)).fold((true, 0.0f32), |a, b| (a.0 && b.0, a.1.max(b.1)));
                c.pause(pause);
                c.set_volume(vol);
            }
        }
    }

    pub fn uses_music(&self) -> bool {
        self.walls.borrow().iter().any(|w| w.content.borrow().as_ref().is_some_and(|c| c.uses_music()))
    }

    /// What each monitor shows now: (monitor, wallpaper key, title).
    pub fn current(&self) -> Vec<(Monitor, String, String)> {
        let v = self.walls.borrow();
        v.iter()
            .map(|w| {
                let c = w.content.borrow();
                (w.mon.clone(), c.as_ref().map(|c| c.wallpaper.key()).unwrap_or_default(), c.as_ref().map(|c| c.wallpaper.title.clone()).unwrap_or_default())
            })
            .collect()
    }

    fn tick(&self) -> f32 {
        let walls = self.walls.borrow().clone();
        let mut wait = 60f32;
        let mut done: Vec<Rc<Content>> = vec![];
        for w in &walls {
            let Some(c) = w.content.borrow().clone() else { continue };
            if !done.iter().any(|d| Rc::ptr_eq(d, &c)) {
                let still = self.settings.borrow().input_forward == 0;
                wait = wait.min(c.tick(if still { (0.5, 0.5) } else { pointer(&w.mon.rect) }));
                done.push(c.clone());
            }
            let moving = w.change.get();
            // Nothing to show until its first frame: the old one stays, and the change waits for it.
            if c.version.get() == 0 && !c.is_program() {
                if let Some((_, p)) = moving {
                    w.change.set(Some((Instant::now(), p)));
                }
                continue;
            }
            let seen = (c.version.get(), self.stale.get());
            if w.seen.get() == seen && moving.is_none() {
                continue;
            }
            let first = w.seen.replace(seen).1 != seen.1;
            if moving.is_some() {
                wait = 0.0;
            }
            if let Err(e) = self.paint(w, &c, first) {
                crate::log(&format!("fondo: {e}"));
                // The graphics card was reset or changed: start clean.
                if [DXGI_ERROR_DEVICE_REMOVED, DXGI_ERROR_DEVICE_RESET].contains(&e.code()) {
                    crate::restart();
                }
            }
        }
        wait
    }

    fn paint(&self, w: &Wall, c: &Content, first: bool) -> Result<()> {
        let layer = *self.layer.borrow();
        let Some(tex) = c.tex() else {
            // A program shows itself in its own window.
            unsafe {
                let _ = ShowWindow(w.hwnd, SW_HIDE);
            }
            return Ok(());
        };
        let (tw, th) = Gpu::size(&tex);
        let r = w.mon.rect;
        let a = c.adjust.get();
        let mode = if a.scaling >= 0 { a.scaling } else { self.settings.borrow().scaling };
        let part = w.part.get();
        let screen = (r.w / part.w) / (r.h / part.h);
        let (sx, sy) = framing(mode, tw as f32 / th as f32, screen, tw as f32, r.w / part.w);
        // uv of the picture = place on the whole area, scaled around its centre.
        let map = [part.w * sx, part.h * sy, (part.x - 0.5) * sx + 0.5, (part.y - 0.5) * sy + 0.5];
        let changing = w.change.get().is_some();
        let (t, at) = match w.change.get() {
            Some((from, at)) => {
                let t = from.elapsed().as_secs_f32() / FADE;
                if t >= 1.0 {
                    w.change.set(None);
                    *w.old.borrow_mut() = None;
                }
                (velvet_gfx::Ease::in_out(t.min(1.0)), at)
            }
            None => (1.0, (0.5, 0.5)),
        };
        let k = tuned(map, &a, (t, r.w / r.h, at));
        let old = w.old.borrow().as_ref().and_then(|o| self.gpu.srv(o).ok());
        let target = self.gpu.rtv(&w.frame)?;
        self.blit.draw(&target, r.w as u32, r.h as u32, &k, &[Some(self.gpu.srv(&tex)?), old]);
        unsafe {
            let back: ID3D11Texture2D = w.swap.GetBuffer(0)?;
            self.gpu.ctx.CopyResource(&back, &w.frame);
            w.swap.Present(0, DXGI_PRESENT(0)).ok()?;
            if first && w.old.borrow().is_none() && GetWindowLongW(w.hwnd, GWL_STYLE) as u32 & WS_VISIBLE.0 == 0 {
                match layer {
                    Some(l) => {
                        l.attach(w.hwnd, r);
                        let _ = ShowWindow(w.hwnd, SW_SHOWNOACTIVATE);
                        l.place(w.hwnd, r);
                    }
                    None => {
                        let _ = SetWindowPos(w.hwnd, Some(HWND_BOTTOM), -32000, 0, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
                    }
                }
            }
        }
        // The glass follows: at once when the picture is new, at 20 a second if asked to be live, else now and then.
        // The last frame of a change counts as new: a still picture brings no other.
        let first = first || (changing && w.change.get().is_none());
        let gap = if self.live_glass.get() { 0.05 } else { 4.0 };
        if first || changing || w.blurred.get().elapsed().as_secs_f32() >= gap {
            w.backdrop.refresh(first || w.blurred.get().elapsed().as_secs_f32() > 1.0);
            w.blurred.set(Instant::now());
            for f in &*self.on_backdrop.borrow() {
                f();
            }
        }
        Ok(())
    }

    /// Off the desktop, leaving Windows' own wallpaper.
    pub fn stop(&self) {
        for w in self.walls.borrow_mut().drain(..) {
            unsafe {
                let _ = DestroyWindow(w.hwnd);
            }
        }
        if self.layer.borrow().is_some() {
            crate::desk::restore();
        }
    }

    /// A copy of what a monitor shows, retouched.
    pub fn still(&self, m: &Monitor, a: Adjust) -> Option<Image> {
        let (w, h) = (m.rect.w as u32, m.rect.h as u32);
        let t = self.gpu.texture(w, h, false).ok()?;
        let k = tuned([1.0, 1.0, 0.0, 0.0], &a, (1.0, m.rect.w / m.rect.h, (0.5, 0.5)));
        self.blit.draw(&self.gpu.rtv(&t).ok()?, w, h, &k, &[Some(self.gpu.srv(&self.picture_at(m)?).ok()?), None]);
        Image::wrap(&self.gpu, t).ok()
    }

    pub fn picture_at(&self, m: &Monitor) -> Option<ID3D11Texture2D> {
        self.walls.borrow().iter().find(|w| w.mon.handle == m.handle).map(|w| w.frame.clone())
    }

    /// The picture of a monitor right now.
    pub fn picture(&self, i: usize) -> Option<ID3D11Texture2D> {
        self.walls.borrow().get(i).map(|w| w.frame.clone())
    }
}

/// How much of the picture each side covers: 1 = exactly the screen, less = cropped, more = bars around it.
fn framing(mode: i32, pic: f32, screen: f32, pic_w: f32, screen_w: f32) -> (f32, f32) {
    let k = pic / screen;
    match mode {
        scaler::FILL => (1.0, 1.0),
        scaler::UNIFORM => if k > 1.0 { (1.0, k) } else { (1.0 / k, 1.0) },
        scaler::NONE => (screen_w / pic_w, screen_w / pic_w * k),
        _ => if k > 1.0 { (1.0 / k, 1.0) } else { (1.0, k) },
    }
}

/// The pointer on that rectangle, 0..1.
fn pointer(r: &Rect) -> (f32, f32) {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    (((p.x as f32 - r.x) / r.w).clamp(0.0, 1.0), ((p.y as f32 - r.y) / r.h).clamp(0.0, 1.0))
}

/// Turns what the layout file says into a wallpaper. Old web ones become the scene that replaces them.
pub fn resolve(key: &str) -> Option<Wallpaper> {
    let scene = |s: &scenes::Scene| Wallpaper::scene(s.id, s.title);
    if let Some(id) = key.strip_prefix("scene:") {
        return scenes::find(id).map(scene);
    }
    let dir = Path::new(key);
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    if let Some(s) = scenes::from_old(&name) {
        return Some(scene(s));
    }
    Wallpaper::open(dir).filter(|w| w.usable())
}

fn default_wallpaper() -> Wallpaper {
    let s = &scenes::SCENES[0];
    Wallpaper::scene(s.id, s.title)
}

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_ERASEBKGND => LRESULT(1),
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        _ => unsafe { DefWindowProcW(h, m, w, l) },
    }
}

#[test]
fn framing_keeps_the_proportions() {
    // A square picture on a 2:1 screen.
    assert_eq!(framing(scaler::UNIFORM_FILL, 1.0, 2.0, 100.0, 200.0), (1.0, 0.5));
    assert_eq!(framing(scaler::UNIFORM, 1.0, 2.0, 100.0, 200.0), (2.0, 1.0));
    assert_eq!(framing(scaler::NONE, 1.0, 2.0, 100.0, 200.0), (2.0, 1.0));
    assert_eq!(framing(scaler::FILL, 1.0, 2.0, 100.0, 200.0), (1.0, 1.0));
}
