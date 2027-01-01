//! What is really behind Velvet's glass when it floats over a program: the windows under it, read live by the graphics
//! card (Windows.Graphics.Capture) and laid over the wallpaper. Each program is read by itself, so Velvet's own windows
//! are never in the picture. It all stays in the card's memory, and nothing is read while only the wallpaper is behind.
//! Windows' capture service sometimes never answers, so it is only asked from workers: the interface must not wait for it.
use crate::{rules, walls, wins};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use velvet_gfx::{Backdrop, GlassPass, Gpu, Rect, Result, rect, window};
use windows::Foundation::{TimeSpan, TypedEventHandler};
use windows::Graphics::Capture::*;
use windows::Graphics::DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat};
use windows::Graphics::SizeInt32;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::System::WinRT::Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::UI::WindowsAndMessaging::IsWindowVisible;
use windows_core::{AgileReference, Interface};

/// The lens looks a little beyond its own edge.
const LENS: f32 = 90.0;
/// Colours pass through the clearest glass; the letters of a program melt.
const HAZE: f32 = 9.0;
/// How long a program may take to give its first picture before it is painted as a plain sheet.
const PATIENCE: Duration = Duration::from_millis(400);
/// Questions to the capture service without an answer. With this many, it has stopped and is not asked for more.
const MOST: usize = 16;
static ASKING: AtomicUsize = AtomicUsize::new(0);
const FORMAT: DirectXPixelFormat = DirectXPixelFormat::B8G8R8A8UIntNormalized;

/// One of Velvet's windows with glass.
struct Pane {
    hwnd: isize,
    /// Its glass, on the screen.
    area: Rect,
    mon: Rect,
    /// There is a program behind it.
    over: bool,
    born: Instant,
}

type Live = (Direct3D11CaptureFramePool, GraphicsCaptureSession);

/// A program being read.
struct Source {
    /// The same window can be read again while an older reading is still opening.
    id: u64,
    hwnd: isize,
    at: Rect,
    born: Instant,
    /// Windows has not answered yet.
    opening: bool,
    /// None when Windows does not let it be read.
    live: Option<Live>,
    size: SizeInt32,
    frame: Option<Direct3D11CaptureFrame>,
}

impl Drop for Source {
    fn drop(&mut self) {
        self.frame = None;
        if let Some(live) = self.live.take() {
            aside(move || close(live));
        }
    }
}

/// Runs `f` in a worker and counts it until it ends.
fn aside(f: impl FnOnce() + Send + 'static) {
    ASKING.fetch_add(1, Ordering::Relaxed);
    crate::sys::spawn(move || {
        f();
        ASKING.fetch_sub(1, Ordering::Relaxed);
    });
}

/// Slow: for a worker.
fn close((pool, session): Live) {
    let _ = session.Close();
    let _ = pool.Close();
}

/// A monitor as it looks without Velvet's windows.
struct Scene {
    mon: Rect,
    tex: ID3D11Texture2D,
    backdrop: Rc<Backdrop>,
    /// The programs in it, from back to front, and where.
    what: Vec<(isize, Rect)>,
    ready: bool,
    measured: Option<Instant>,
}

#[derive(Default)]
struct State {
    device: Option<IDirect3DDevice>,
    pass: Option<Rc<GlassPass>>,
    panes: Vec<Pane>,
    sources: Vec<Source>,
    scenes: Vec<Scene>,
    drawn: Option<Instant>,
    /// A drawing is on its way.
    queued: bool,
    /// So is the one that reads the brightness when all is still.
    settling: bool,
    clock: Option<u64>,
}

thread_local! {
    static STATE: RefCell<State> = Default::default();
}

/// The picture behind that window when there is a program under its glass. `glass` is where it was drawn last, on its
/// monitor `mon`; None when it drew none.
pub fn at(win: &window::Window, glass: Option<Rect>, mon: Rect) -> Option<Rc<Backdrop>> {
    if crate::desk::DETACHED.load(Ordering::Relaxed) {
        return None;
    }
    let hwnd = win.hwnd.0 as isize;
    STATE.with(|s| {
        let s = &mut *s.borrow_mut();
        let i = s.panes.iter().position(|p| p.hwnd == hwnd);
        let Some(g) = glass else {
            i.map(|i| s.panes.swap_remove(i));
            return None;
        };
        let area = rect(g.x + mon.x, g.y + mon.y, g.w, g.h);
        match i {
            Some(i) => {
                let p = &mut s.panes[i];
                let near = |a: f32, b: f32| (a - b).abs() < 2.0;
                let same = p.mon == mon && near(p.area.x, area.x) && near(p.area.y, area.y) && near(p.area.w, area.w) && near(p.area.h, area.h);
                if !same {
                    (p.area, p.mon) = (area, mon);
                    s.later(0);
                }
            }
            None => {
                s.panes.push(Pane { hwnd, area, mon, over: false, born: Instant::now() });
                // A panel that opens over a program already being read has the right picture from its first frame.
                s.look();
            }
        }
        let over = s.panes.iter().any(|p| p.hwnd == hwnd && p.over);
        s.scenes.iter().find(|c| over && c.ready && c.mon == mon).map(|c| c.backdrop.clone())
    })
}

pub fn start() {
    if let Some(w) = walls::get() {
        w.on_backdrop(|| STATE.with(|s| {
            let s = &mut *s.borrow_mut();
            if !s.scenes.is_empty() {
                s.later(0);
            }
        }));
    }
}

/// Windows opened, closed or moved.
pub fn changed() {
    STATE.with(|s| s.borrow_mut().look());
}

impl State {
    /// Which programs each piece of glass has behind.
    fn look(&mut self) {
        // Windows are painted a moment before they are shown.
        self.panes.retain(|p| p.born.elapsed().as_millis() < 500 || unsafe { IsWindowVisible(HWND(p.hwnd as _)).as_bool() });
        if self.panes.is_empty() {
            self.sources.clear();
            self.scenes.clear();
            if let Some(t) = self.clock.take() {
                window::stop_timer(t);
            }
            return;
        }
        // Notices cover almost everything; this catches what moves without being in front.
        self.clock.get_or_insert_with(|| window::timer(1000, true, changed));
        let list: Vec<isize> = wins::all().iter().map(|h| h.0 as isize).collect();
        let mut known: Vec<(isize, Option<Rect>)> = vec![];
        let mut need: Vec<(usize, Rect, Rect)> = vec![];
        for p in &mut self.panes {
            // Only what is below it; a window that has just been made may not be in the list yet.
            let from = list.iter().position(|h| *h == p.hwnd).map_or(0, |i| i + 1);
            let over = behind(&p.area.inset(-LENS / 3.0), &p.area, list[from..].iter().enumerate().map(|(i, h)| (from + i, *h)), |h| {
                if let Some(k) = known.iter().find(|k| k.0 == h) {
                    return k.1;
                }
                let w = HWND(h as _);
                let r = wins::is_app_window(w).then(|| wins::frame(w));
                known.push((h, r));
                r
            });
            if p.over != !over.is_empty() {
                p.over = !over.is_empty();
                window::redraw(p.hwnd);
            }
            for (i, r) in over {
                if !need.iter().any(|n| n.0 == i && n.2 == p.mon) {
                    need.push((i, r, p.mon));
                }
            }
        }
        self.sources.retain(|s| need.iter().any(|n| list[n.0] == s.hwnd));
        need.sort_by_key(|n| std::cmp::Reverse(n.0));
        for (i, r, _) in &need {
            match self.sources.iter_mut().find(|s| s.hwnd == list[*i]) {
                Some(s) => s.at = *r,
                None => {
                    let s = self.open(list[*i], *r);
                    self.sources.push(s);
                    self.later(PATIENCE.as_millis() as u64 + 20);
                }
            }
        }
        self.scenes.retain(|c| need.iter().any(|n| n.2 == c.mon));
        let mut mons: Vec<Rect> = vec![];
        need.iter().for_each(|n| if !mons.contains(&n.2) { mons.push(n.2) });
        let mut new = false;
        for m in mons {
            let what: Vec<(isize, Rect)> = need.iter().filter(|n| n.2 == m).map(|n| (list[n.0], n.1)).collect();
            match self.scenes.iter_mut().find(|c| c.mon == m) {
                Some(c) if c.what == what => {}
                Some(c) => (c.what, c.measured, new) = (what, None, true),
                None => match self.scene(m, what) {
                    Ok(c) => {
                        self.scenes.push(c);
                        new = true;
                    }
                    Err(e) => crate::log(&format!("cristal sobre programas: {e}")),
                },
            }
        }
        if new {
            self.draw();
        }
    }

    fn scene(&mut self, mon: Rect, what: Vec<(isize, Rect)>) -> Result<Scene> {
        let gpu = crate::gpu();
        if self.pass.is_none() {
            self.pass = Some(Rc::new(GlassPass::new(&gpu)?));
        }
        let tex = gpu.texture(mon.w as u32, mon.h as u32, false)?;
        let backdrop = Rc::new(Backdrop::new(&gpu, self.pass.as_ref().unwrap(), &tex)?);
        backdrop.haze.set(HAZE);
        Ok(Scene { mon, tex, backdrop, what, ready: false, measured: None })
    }

    fn open(&mut self, hwnd: isize, at: Rect) -> Source {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let mut s = Source { id, hwnd, at, born: Instant::now(), opening: false, live: None, size: SizeInt32::default(), frame: None };
        let failed = move |e: String| crate::log(&format!("cristal: no se puede leer {}: {e}", wins::class_of(HWND(hwnd as _))));
        if ASKING.load(Ordering::Relaxed) >= MOST {
            failed("la captura de Windows no responde".into());
            return s;
        }
        match self.device().and_then(|d| AgileReference::new(&d)) {
            Ok(d) => {
                s.opening = true;
                let gap = gap();
                aside(move || {
                    let r = d.resolve().and_then(|d| read(&d, hwnd, id, gap));
                    window::post(move || opened(id, r.map_err(|e| failed(e.to_string())).ok()));
                });
            }
            Err(e) => failed(e.to_string()),
        }
        s
    }

    fn device(&mut self) -> Result<IDirect3DDevice> {
        if self.device.is_none() {
            self.device = Some(unsafe { CreateDirect3D11DeviceFromDXGIDevice(&crate::gpu().dxgi)? }.cast()?);
        }
        Ok(self.device.clone().unwrap())
    }

    fn arrived(&mut self, id: u64) {
        let Some(s) = self.sources.iter_mut().find(|s| s.id == id) else { return };
        let Some((pool, _)) = &s.live else { return };
        let (mut count, first) = (0, s.frame.is_none());
        while let Ok(f) = pool.TryGetNextFrame() {
            if let Some(old) = s.frame.replace(f) {
                let _ = old.Close();
            }
            count += 1;
        }
        let Some(f) = s.frame.as_ref().filter(|_| count > 0) else { return };
        let size = f.ContentSize().unwrap_or(s.size);
        let grown = (size.Width, size.Height) != (s.size.Width, s.size.Height);
        // What changed in the program, when Windows tells: a video far from the glass is no reason to draw.
        let parts: Vec<Rect> = f.DirtyRegions().map(|v| v.into_iter().map(|r| rect(s.at.x + r.X as f32, s.at.y + r.Y as f32, r.Width as f32, r.Height as f32)).collect()).unwrap_or_default();
        if grown && let Some(d) = &self.device {
            s.size = size;
            let _ = pool.Recreate(d, FORMAT, 2, size);
        }
        let touches = |r: &Rect| self.panes.iter().any(|p| p.over && p.area.inset(-LENS).intersects(r));
        if first || grown || count > 1 || parts.is_empty() || parts.iter().any(touches) {
            self.later(0);
        }
    }

    /// Draws in `ms`, and never more often than `gap`.
    fn later(&mut self, ms: u64) {
        if ms > 0 {
            window::timer(ms, false, || STATE.with(|s| s.borrow_mut().later(0)));
        } else if !std::mem::replace(&mut self.queued, true) {
            let wait = gap().saturating_sub(self.drawn.map_or(u64::MAX, |t| t.elapsed().as_millis() as u64));
            window::timer(wait, false, || STATE.with(|s| {
                let s = &mut *s.borrow_mut();
                s.queued = false;
                s.look();
                s.draw();
            }));
        }
    }

    fn draw(&mut self) {
        let gpu = crate::gpu();
        self.drawn = Some(Instant::now());
        let mut unsure = false;
        for c in &mut self.scenes {
            let on: Vec<&Source> = c.what.iter().filter_map(|w| self.sources.iter().find(|s| s.hwnd == w.0)).collect();
            if on.iter().any(|s| s.frame.is_none() && (s.opening || s.live.is_some()) && s.born.elapsed() < PATIENCE) {
                continue;
            }
            if let Some(w) = walls::picture_on(&c.mon).filter(|w| Gpu::size(w) == Gpu::size(&c.tex)) {
                unsafe { gpu.ctx.CopyResource(&c.tex, &w) };
            }
            for s in on {
                if s.frame.as_ref().is_none_or(|f| lay(&gpu, f, s, c).is_err()) {
                    sheet(&gpu, s, c);
                }
            }
            // Its brightness is slow to read: now and then, and once more when it has settled.
            let measure = c.measured.is_none_or(|t| t.elapsed().as_millis() > 400);
            c.backdrop.refresh(measure);
            if measure {
                c.measured = Some(Instant::now());
            }
            unsure |= !measure;
            c.ready = true;
            self.panes.iter().filter(|p| p.over && p.mon == c.mon).for_each(|p| window::redraw(p.hwnd));
        }
        if unsure && !std::mem::replace(&mut self.settling, true) {
            window::timer(450, false, || STATE.with(|s| {
                let s = &mut *s.borrow_mut();
                s.settling = false;
                s.later(0);
            }));
        }
    }
}

/// Starts reading a program. Slow: for a worker.
fn read(device: &IDirect3DDevice, hwnd: isize, id: u64, gap: u64) -> Result<(Live, SizeInt32)> {
    let item: GraphicsCaptureItem = unsafe { windows_core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?.CreateForWindow(HWND(hwnd as _))? };
    let size = item.Size()?;
    let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(device, FORMAT, 2, size)?;
    pool.FrameArrived(&TypedEventHandler::new(move |_, _| {
        window::post(move || STATE.with(|s| s.borrow_mut().arrived(id)));
        Ok(())
    }))?;
    let session = pool.CreateCaptureSession(&item)?;
    // Without this (Windows 10) there would be a yellow frame around the program: better a plain sheet.
    session.SetIsBorderRequired(false)?;
    let _ = session.SetIsCursorCaptureEnabled(false);
    let _ = session.SetMinUpdateInterval(TimeSpan { duration: gap as i64 * 10_000 });
    session.StartCapture()?;
    Ok(((pool, session), size))
}

/// The worker's answer. None: it cannot be read.
fn opened(id: u64, got: Option<(Live, SizeInt32)>) {
    STATE.with(|s| {
        let s = &mut *s.borrow_mut();
        let Some(i) = s.sources.iter().position(|x| x.id == id) else {
            // Nobody needs it any more.
            if let Some((live, _)) = got {
                aside(move || close(live));
            }
            return;
        };
        let x = &mut s.sources[i];
        x.opening = false;
        if let Some((live, size)) = got {
            (x.live, x.size) = (Some(live), size);
            // Its first picture may have come before this answer, and a still program gives no other.
            s.arrived(id);
        } else {
            s.later(0);
        }
    });
}

/// Milliseconds between two drawings.
fn gap() -> u64 {
    if rules::optimized() { 250 } else { 33 }
}

/// The windows behind `area`, from front to back, until one hides the rest. `wide` is what the lens can see.
fn behind(wide: &Rect, area: &Rect, list: impl Iterator<Item = (usize, isize)>, mut frame: impl FnMut(isize) -> Option<Rect>) -> Vec<(usize, Rect)> {
    let mut v = vec![];
    for (i, h) in list {
        let Some(r) = frame(h).filter(|r| r.intersects(wide)) else { continue };
        v.push((i, r));
        // Glass at the very edge of the screen has nothing beyond it.
        if r.x <= area.x && r.y <= area.y && r.right() >= area.right() && r.bottom() >= area.bottom() {
            break;
        }
    }
    // Only beside the glass: nothing under it.
    if v.iter().any(|(_, r)| r.intersects(area)) { v } else { vec![] }
}

/// Where a picture of `size` at `at` falls on the monitor: its corner there, and the part of the picture that is inside.
fn clip(at: (i32, i32), size: (i32, i32), mon: (i32, i32)) -> Option<((u32, u32), [u32; 4])> {
    let (x0, y0) = ((-at.0).max(0), (-at.1).max(0));
    let (x1, y1) = (size.0.min(mon.0 - at.0), size.1.min(mon.1 - at.1));
    (x0 < x1 && y0 < y1).then(|| (((at.0 + x0) as u32, (at.1 + y0) as u32), [x0 as u32, y0 as u32, x1 as u32, y1 as u32]))
}

fn lay(gpu: &Gpu, f: &Direct3D11CaptureFrame, s: &Source, c: &Scene) -> Result<()> {
    let tex: ID3D11Texture2D = unsafe { f.Surface()?.cast::<IDirect3DDxgiInterfaceAccess>()?.GetInterface()? };
    let (full, now) = (Gpu::size(&tex), f.ContentSize()?);
    let size = ((full.0 as i32).min(now.Width), (full.1 as i32).min(now.Height));
    let at = ((s.at.x - c.mon.x) as i32, (s.at.y - c.mon.y) as i32);
    if let Some(((x, y), b)) = clip(at, size, (c.mon.w as i32, c.mon.h as i32)) {
        let part = D3D11_BOX { left: b[0], top: b[1], front: 0, right: b[2], bottom: b[3], back: 1 };
        // shortcut: the rounded corners of the window come out dark, blend them if glass ever sits on one for long.
        unsafe { gpu.ctx.CopySubresourceRegion(&c.tex, 0, x, y, 0, &tex, 0, Some(&part)) };
    }
    Ok(())
}

/// A program that cannot be read: a plain sheet in the colour of Windows' apps.
fn sheet(gpu: &Gpu, s: &Source, c: &Scene) {
    let v = if crate::desktop::light_programs() { 0.95 } else { 0.13 };
    let (x, y) = (s.at.x - c.mon.x, s.at.y - c.mon.y);
    let r = RECT { left: x as i32, top: y as i32, right: (x + s.at.w) as i32, bottom: (y + s.at.h) as i32 };
    if let (Ok(ctx), Ok(t)) = (gpu.ctx.cast::<ID3D11DeviceContext1>(), gpu.rtv(&c.tex)) {
        unsafe { ctx.ClearView(&t, &[v, v, v, 1.0], Some(&[r])) };
    }
}

#[test]
fn only_what_is_really_behind() {
    let island = rect(800.0, 0.0, 300.0, 40.0);
    let look = |w: &[Rect]| behind(&island.inset(-30.0), &island, (0..w.len()).map(|i| (i, i as isize)), |h| Some(w[h as usize])).iter().map(|x| x.0).collect::<Vec<_>>();
    let (full, left, far) = (rect(0.0, 0.0, 1920.0, 1020.0), rect(0.0, 0.0, 900.0, 1020.0), rect(0.0, 500.0, 400.0, 300.0));
    assert_eq!(look(&[far, left, full, full]), [1, 2]);
    assert_eq!(look(&[far]), Vec::<usize>::new());
    // Beside it and not under it.
    assert_eq!(look(&[rect(0.0, 0.0, 780.0, 1020.0)]), Vec::<usize>::new());
}

#[test]
fn a_maximized_window_loses_its_border() {
    assert_eq!(clip((-8, -8), (1936, 1036), (1920, 1080)), Some(((0, 0), [8, 8, 1928, 1036])));
    assert_eq!(clip((100, 50), (200, 100), (1920, 1080)), Some(((100, 50), [0, 0, 200, 100])));
    assert_eq!(clip((1900, 0), (200, 100), (1920, 1080)), Some(((1900, 0), [0, 0, 20, 100])));
    assert_eq!(clip((1920, 0), (200, 100), (1920, 1080)), None);
}

#[test]
fn a_capture_service_that_never_answers_does_not_stop_the_interface() {
    let (free, held) = std::sync::mpsc::channel::<()>();
    let t = Instant::now();
    aside(move || {
        let _ = held.recv();
    });
    assert!(t.elapsed() < Duration::from_secs(2) && ASKING.load(Ordering::Relaxed) == 1);
    drop(free);
    while ASKING.load(Ordering::Relaxed) > 0 {
        assert!(t.elapsed() < Duration::from_secs(10));
        std::thread::yield_now();
    }
}
