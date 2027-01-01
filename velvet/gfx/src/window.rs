//! Windows drawn by the GPU: a transparent composition window per surface, one event loop for all of them.
//! Nothing runs while nothing changes: the loop sleeps until a message, a timer or a worker's result.
use crate::{Button, Canvas, Color, Event, Gpu, Rect, Result, Ui, rect};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use windows::System::DispatcherQueueController;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::{Compositor, ContainerVisual, SpriteVisual};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::*;
use windows::Win32::System::WinRT::Composition::{ICompositorDesktopInterop, ICompositorInterop};
use windows::Win32::System::WinRT::{CreateDispatcherQueueController, DQTAT_COM_NONE, DQTYPE_THREAD_CURRENT, DispatcherQueueOptions};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::{DragAcceptFiles, DragFinish, DragQueryFileW, HDROP};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{HSTRING, Interface, PCWSTR, w};
use windows_numerics::{Vector2, Vector3};

pub trait View {
    fn paint(&mut self, ui: &mut Ui, win: &Window);
    /// Raw messages, before the window handles them. `Some` stops there.
    fn message(&mut self, _win: &Window, _msg: u32, _w: WPARAM, _l: LPARAM) -> Option<isize> {
        None
    }
    /// The user or the system asks to close. False keeps it open.
    fn close(&mut self, _win: &Window) -> bool {
        true
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// Borderless and out of Alt+Tab.
    Overlay { topmost: bool, activate: bool, click_through: bool },
    /// Normal window that draws its own title bar.
    App,
}

/// Frosted panel behind the content (blurs whatever windows are below). Pixels are logical.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Blur {
    pub rect: Rect,
    pub radius: f32,
}

pub struct Window {
    pub hwnd: HWND,
    pub kind: Kind,
    gpu: Rc<Gpu>,
    swap: IDXGISwapChain1,
    size: Cell<(u32, u32)>,
    pub ui: RefCell<Ui>,
    view: RefCell<Box<dyn View>>,
    queue: RefCell<Vec<Event>>,
    dirty: Cell<bool>,
    animating: Cell<bool>,
    last: Cell<Instant>,
    wake: Cell<Option<Instant>>,
    shown: Cell<bool>,
    /// Nobody can see it (another window covers it): it is not painted.
    resting: Cell<bool>,
    /// On its way out: it no longer listens.
    closing: Cell<bool>,
    region: RefCell<Vec<(Rect, f32)>>,
    /// App windows: strip that moves the window, wherever no control is.
    pub caption: Cell<Rect>,
    pub min_size: Cell<(f32, f32)>,
    /// Everything in it drawn larger or smaller than the screen asks for.
    pub zoom: Cell<f32>,
    _target: DesktopWindowTarget,
    pub root: ContainerVisual,
    content: SpriteVisual,
    blurs: RefCell<Vec<(Blur, SpriteVisual)>>,
    tracking: Cell<bool>,
}

struct Loop {
    windows: RefCell<Vec<Rc<Window>>>,
    compositor: RefCell<Option<Compositor>>,
    dispatcher: RefCell<Option<DispatcherQueueController>>,
    /// Painted every pass of the loop while the closure returns true: the wallpapers.
    ticks: RefCell<Vec<Box<dyn FnMut() -> Option<f32>>>>,
    timers: RefCell<HashMap<u64, (Instant, Option<Duration>, Rc<dyn Fn()>)>>,
    next: Cell<u64>,
}

thread_local! {
    static LOOP: Loop = Loop {
        windows: Default::default(),
        compositor: Default::default(),
        dispatcher: Default::default(),
        ticks: Default::default(),
        timers: Default::default(),
        next: Cell::new(1),
    };
}

type Task = Box<dyn FnOnce() + Send>;
static TASKS: Mutex<Vec<Task>> = Mutex::new(vec![]);
static THREAD: AtomicU32 = AtomicU32::new(0);

/// Runs `f` on the interface thread. Callable from any thread.
pub fn post(f: impl FnOnce() + Send + 'static) {
    TASKS.lock().unwrap().push(Box::new(f));
    let t = THREAD.load(Ordering::Relaxed);
    if t != 0 {
        unsafe {
            let _ = PostThreadMessageW(t, WM_NULL, WPARAM(0), LPARAM(0));
        }
    }
}

/// Asks for a repaint of one of our windows.
pub fn redraw(hwnd: isize) {
    LOOP.with(|l| l.windows.borrow().iter().filter(|w| w.hwnd.0 as isize == hwnd).for_each(|w| w.redraw()));
}

/// Runs `f` in `ms`, and again every `ms` if `repeat`. Returns an id for `stop_timer`.
pub fn timer(ms: u64, repeat: bool, f: impl Fn() + 'static) -> u64 {
    LOOP.with(|l| {
        let id = l.next.replace(l.next.get() + 1);
        let d = Duration::from_millis(ms);
        l.timers.borrow_mut().insert(id, (Instant::now() + d, repeat.then_some(d), Rc::new(f)));
        id
    })
}

pub fn stop_timer(id: u64) {
    LOOP.with(|l| l.timers.borrow_mut().remove(&id));
}

/// A painter that is not a `Window` (wallpapers). It returns how many seconds it can wait, or None to stop for good.
pub fn on_frame(f: impl FnMut() -> Option<f32> + 'static) {
    LOOP.with(|l| l.ticks.borrow_mut().push(Box::new(f)));
}

fn compositor() -> Result<Compositor> {
    LOOP.with(|l| {
        if let Some(c) = l.compositor.borrow().as_ref() {
            return Ok(c.clone());
        }
        let o = DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_NONE,
        };
        *l.dispatcher.borrow_mut() = Some(unsafe { CreateDispatcherQueueController(o)? });
        let c = Compositor::new()?;
        *l.compositor.borrow_mut() = Some(c.clone());
        Ok(c)
    })
}

fn class() -> PCWSTR {
    const NAME: PCWSTR = w!("VelvetWindow");
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| unsafe {
        let module = GetModuleHandleW(None).unwrap_or_default();
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: CS_DBLCLKS,
            lpfnWndProc: Some(proc),
            hInstance: module.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            // Resource 1 is the app's icon, when the program has one.
            hIcon: LoadIconW(Some(module.into()), PCWSTR(1 as _)).unwrap_or_default(),
            lpszClassName: NAME,
            ..Default::default()
        };
        RegisterClassExW(&wc);
    });
    NAME
}

impl Window {
    /// `r` in screen pixels. The window starts hidden.
    pub fn new(gpu: &Rc<Gpu>, title: &str, kind: Kind, r: Rect, view: Box<dyn View>) -> Result<Rc<Window>> {
        let name = class();
        let c = compositor()?;
        let (ex, style) = match kind {
            Kind::Overlay { topmost, activate, click_through } => {
                let mut ex = WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW;
                if topmost {
                    ex |= WS_EX_TOPMOST;
                }
                if !activate {
                    ex |= WS_EX_NOACTIVATE;
                }
                if click_through {
                    ex |= WS_EX_TRANSPARENT | WS_EX_LAYERED;
                }
                (ex, WS_POPUP)
            }
            Kind::App => (WS_EX_NOREDIRECTIONBITMAP | WS_EX_APPWINDOW, WS_OVERLAPPEDWINDOW),
        };
        unsafe {
            let (w, h) = (r.w.max(1.0) as u32, r.h.max(1.0) as u32);
            let hwnd = CreateWindowExW(
                ex,
                name,
                &HSTRING::from(title),
                style,
                r.x as i32,
                r.y as i32,
                w as i32,
                h as i32,
                None,
                None,
                Some(GetModuleHandleW(None)?.into()),
                None,
            )?;
            if matches!(kind, Kind::Overlay { click_through: true, .. }) {
                let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);
            }
            if kind == Kind::App {
                let dark = windows_core::BOOL(1);
                let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &dark as *const _ as _, 4);
            }
            let (w, h) = client(hwnd);
            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: w,
                Height: h,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 2,
                Scaling: DXGI_SCALING_STRETCH,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
                ..Default::default()
            };
            let dxgi: IDXGIFactory2 = gpu.dxgi.GetAdapter()?.GetParent()?;
            let swap = dxgi.CreateSwapChainForComposition(&gpu.device, &desc, None)?;

            let target = c.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(hwnd, false)?;
            let root = c.CreateContainerVisual()?;
            root.SetRelativeSizeAdjustment(Vector2 { x: 1.0, y: 1.0 })?;
            target.SetRoot(&root)?;
            let content = c.CreateSpriteVisual()?;
            let surface = c.cast::<ICompositorInterop>()?.CreateCompositionSurfaceForSwapChain(&swap)?;
            let brush = c.CreateSurfaceBrushWithSurface(&surface)?;
            brush.SetStretch(windows::UI::Composition::CompositionStretch::None)?;
            brush.SetHorizontalAlignmentRatio(0.0)?;
            brush.SetVerticalAlignmentRatio(0.0)?;
            content.SetBrush(&brush)?;
            content.SetSize(Vector2 { x: w as f32, y: h as f32 })?;
            root.Children()?.InsertAtTop(&content)?;

            let scale = GetDpiForWindow(hwnd) as f32 / 96.0;
            let win = Rc::new(Window {
                hwnd,
                kind,
                gpu: gpu.clone(),
                swap,
                size: Cell::new((w, h)),
                ui: RefCell::new(Ui::new(Canvas::new(gpu, scale)?)),
                view: RefCell::new(view),
                queue: Default::default(),
                dirty: Cell::new(true),
                animating: Cell::new(false),
                last: Cell::new(Instant::now()),
                wake: Cell::new(None),
                shown: Cell::new(false),
                resting: Cell::new(false),
                closing: Cell::new(false),
                region: Default::default(),
                caption: Cell::new(Rect::default()),
                min_size: Cell::new((0.0, 0.0)),
                zoom: Cell::new(1.0),
                _target: target,
                root,
                content,
                blurs: Default::default(),
                tracking: Cell::new(false),
            });
            LOOP.with(|l| l.windows.borrow_mut().push(win.clone()));
            if kind == Kind::App {
                // Now that `handle` answers, Windows asks again for the client area: the whole window, without its title bar.
                let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
            }
            Ok(win)
        }
    }

    pub fn scale(&self) -> f32 {
        unsafe { GetDpiForWindow(self.hwnd) as f32 / 96.0 * self.zoom.get() }
    }

    /// Asks for a repaint.
    pub fn redraw(&self) {
        self.dirty.set(true);
    }

    pub fn rest(&self, on: bool) {
        if self.resting.replace(on) && !on {
            self.dirty.set(true);
        }
    }

    pub fn is_resting(&self) -> bool {
        self.resting.get()
    }

    pub fn is_shown(&self) -> bool {
        self.shown.get()
    }

    /// Paints and appears, so the first thing on screen is already the right picture.
    pub fn show(&self, activate: bool) {
        self.shown.set(true);
        self.dirty.set(true);
        self.render();
        unsafe {
            let _ = ShowWindow(self.hwnd, if activate { SW_SHOW } else { SW_SHOWNOACTIVATE });
            if activate {
                front(self.hwnd);
                let _ = SetFocus(Some(self.hwnd));
            }
        }
    }

    pub fn hide(&self) {
        self.shown.set(false);
        self.animating.set(false);
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    pub fn destroy(&self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }

    /// Screen pixels.
    pub fn set_rect(&self, r: Rect) {
        unsafe {
            let _ = SetWindowPos(self.hwnd, None, r.x as i32, r.y as i32, r.w.max(1.0) as i32, r.h.max(1.0) as i32, SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }

    pub fn rect(&self) -> Rect {
        let mut r = RECT::default();
        unsafe {
            let _ = GetWindowRect(self.hwnd, &mut r);
        }
        rect(r.left as f32, r.top as f32, (r.right - r.left) as f32, (r.bottom - r.top) as f32)
    }

    pub fn set_opacity(&self, o: f32) {
        let _ = self.root.SetOpacity(o.clamp(0.0, 1.0));
    }

    /// Moves everything inside the window, in logical pixels, without painting again.
    pub fn set_offset(&self, x: f32, y: f32) {
        let s = self.scale();
        let _ = self.root.SetOffset(Vector3 { x: x * s, y: y * s, z: 0.0 });
    }

    /// Fades in from `scale`, moved by `from` (logical pixels). Windows' compositor does it: no repaints.
    pub fn enter(&self, from: (f32, f32), scale: f32, seconds: f32) {
        let _ = self.motion(from, scale, seconds, true);
    }

    /// The opposite, and then the window is destroyed.
    pub fn leave(&self, to: (f32, f32), scale: f32, seconds: f32) {
        self.closing.set(true);
        let _ = self.motion(to, scale, seconds, false);
        let h = self.hwnd.0 as isize;
        timer((seconds * 1000.0) as u64 + 10, false, move || unsafe {
            let _ = DestroyWindow(HWND(h as _));
        });
    }

    fn motion(&self, away: (f32, f32), scale: f32, seconds: f32, enter: bool) -> Result<()> {
        let c = compositor()?;
        let (w, h) = self.size.get();
        let s = self.scale();
        self.root.SetCenterPoint(Vector3 { x: w as f32 / 2.0, y: h as f32 / 2.0, z: 0.0 })?;
        let time = windows::Foundation::TimeSpan { duration: (seconds * 1e7) as i64 };
        // Quick start and a soft landing; leaving is shorter and plainer.
        let ease = c.CreateCubicBezierEasingFunction(Vector2 { x: 0.16, y: 1.0 }, Vector2 { x: 0.3, y: 1.0 })?;
        let (out, one, zero) = (Vector3 { x: away.0 * s, y: away.1 * s, z: 0.0 }, Vector3 { x: 1.0, y: 1.0, z: 1.0 }, Vector3::default());
        let small = Vector3 { x: scale, y: scale, z: 1.0 };
        let vector = |a: Vector3, b: Vector3| -> Result<_> {
            let k = c.CreateVector3KeyFrameAnimation()?;
            k.InsertKeyFrame(0.0, a)?;
            k.InsertKeyFrameWithEasingFunction(1.0, b, &ease)?;
            k.SetDuration(time)?;
            Ok(k)
        };
        let o = c.CreateScalarKeyFrameAnimation()?;
        o.InsertKeyFrame(0.0, if enter { 0.0 } else { 1.0 })?;
        o.InsertKeyFrameWithEasingFunction(1.0, if enter { 1.0 } else { 0.0 }, &ease)?;
        o.SetDuration(time)?;
        self.root.StartAnimation(&HSTRING::from("Opacity"), &o)?;
        let (a, b) = if enter { (out, zero) } else { (zero, out) };
        self.root.StartAnimation(&HSTRING::from("Offset"), &vector(a, b)?)?;
        let (a, b) = if enter { (small, one) } else { (one, small) };
        self.root.StartAnimation(&HSTRING::from("Scale"), &vector(a, b)?)
    }

    /// Moves what the window shows (logical pixels) and leaves it there.
    pub fn slide(&self, to: (f32, f32), seconds: f32) {
        let s = self.scale();
        let r = (|| -> Result<()> {
            let c = compositor()?;
            let k = c.CreateVector3KeyFrameAnimation()?;
            let ease = c.CreateCubicBezierEasingFunction(Vector2 { x: 0.2, y: 0.9 }, Vector2 { x: 0.3, y: 1.0 })?;
            k.InsertKeyFrameWithEasingFunction(1.0, Vector3 { x: to.0 * s, y: to.1 * s, z: 0.0 }, &ease)?;
            k.SetDuration(windows::Foundation::TimeSpan { duration: (seconds * 1e7) as i64 })?;
            self.root.StartAnimation(&HSTRING::from("Offset"), &k)
        })();
        if let Err(e) = r {
            eprintln!("slide: {e}");
        }
    }

    /// Lets the pointer reach what is below, while there is nothing to see here.
    pub fn let_through(&self, on: bool) {
        unsafe {
            let ex = GetWindowLongW(self.hwnd, GWL_EXSTYLE) as u32;
            let bits = (WS_EX_TRANSPARENT | WS_EX_LAYERED).0;
            SetWindowLongW(self.hwnd, GWL_EXSTYLE, if on { ex | bits } else { ex & !bits } as i32);
            if on {
                let _ = SetLayeredWindowAttributes(self.hwnd, COLORREF(0), 255, LWA_ALPHA);
            }
        }
    }

    /// Frosted panels behind the content.
    pub fn set_blurs(&self, want: &[Blur]) {
        let mut have = self.blurs.borrow_mut();
        if have.len() == want.len() && have.iter().zip(want).all(|(a, b)| a.0 == *b) {
            return;
        }
        let s = self.scale();
        let r = (|| -> Result<()> {
            let c = compositor()?;
            if have.is_empty() && !want.is_empty() {
                let on = windows_core::BOOL(1);
                unsafe { DwmSetWindowAttribute(self.hwnd, DWMWA_USE_HOSTBACKDROPBRUSH, &on as *const _ as _, 4)? };
            }
            while have.len() > want.len() {
                let (_, v) = have.pop().unwrap();
                self.root.Children()?.Remove(&v)?;
            }
            for (i, b) in want.iter().enumerate() {
                if i == have.len() {
                    let v = c.CreateSpriteVisual()?;
                    v.SetBrush(&c.CreateHostBackdropBrush()?)?;
                    self.root.Children()?.InsertAtBottom(&v)?;
                    have.push((*b, v));
                }
                let v = &have[i].1;
                v.SetOffset(Vector3 { x: b.rect.x * s, y: b.rect.y * s, z: 0.0 })?;
                let size = Vector2 { x: b.rect.w * s, y: b.rect.h * s };
                v.SetSize(size)?;
                let g = c.CreateRoundedRectangleGeometry()?;
                g.SetSize(size)?;
                let k = (b.radius * s).min(size.x / 2.0).min(size.y / 2.0);
                g.SetCornerRadius(Vector2 { x: k, y: k })?;
                v.SetClip(&c.CreateGeometricClipWithGeometry(&g)?)?;
                have[i].0 = *b;
            }
            Ok(())
        })();
        if let Err(e) = r {
            eprintln!("blur: {e}");
        }
    }

    /// Runs `f` with the view, if it is of type `T` and not busy painting.
    pub fn with_view<R>(&self, f: impl FnOnce(&mut dyn View) -> R) -> Option<R> {
        self.view.try_borrow_mut().ok().map(|mut v| f(&mut **v))
    }

    /// Paints now. Returns whether another frame is needed.
    pub fn render(&self) -> bool {
        let (Ok(mut ui), Ok(mut view)) = (self.ui.try_borrow_mut(), self.view.try_borrow_mut()) else {
            return true;
        };
        self.dirty.set(false);
        self.wake.set(None);
        for e in self.queue.take() {
            ui.event(e);
        }
        let now = Instant::now();
        let dt = if self.animating.get() { (now - self.last.get()).as_secs_f32().min(0.1) } else { 1.0 / 60.0 };
        // `time` keeps real time even when frames are far apart.
        let idle = (now - self.last.get()).as_secs_f64() - dt as f64;
        if idle > 0.0 {
            ui.time += idle;
        }
        self.last.set(now);
        let r = (|| -> Result<bool> {
            let (w, h) = unsafe { client(self.hwnd) };
            if (w, h) != self.size.get() {
                unsafe { self.swap.ResizeBuffers(2, w, h, DXGI_FORMAT_UNKNOWN, DXGI_SWAP_CHAIN_FLAG(0))? };
                self.content.SetSize(Vector2 { x: w as f32, y: h as f32 })?;
                self.size.set((w, h));
            }
            let scale = self.scale();
            if scale != ui.c.scale {
                ui.c.set_scale(scale);
            }
            let tex: ID3D11Texture2D = unsafe { self.swap.GetBuffer(0)? };
            ui.c.begin(&tex, Color::CLEAR)?;
            ui.begin(dt);
            view.paint(&mut ui, self);
            let more = ui.end();
            ui.c.end()?;
            drop(tex);
            unsafe { self.swap.Present(0, DXGI_PRESENT(0)).ok()? };
            Ok(more)
        })();
        let more = match r {
            Ok(m) => m,
            Err(e) => {
                eprintln!("paint: {e}");
                false
            }
        };
        self.animating.set(more);
        self.wake.set(ui.wake.map(|s| now + Duration::from_secs_f32(s.clamp(0.0, 86400.0))));
        if matches!(self.kind, Kind::Overlay { click_through: false, .. }) && *self.region.borrow() != ui.shapes {
            *self.region.borrow_mut() = ui.shapes.clone();
            unsafe { self.apply_region(&ui.shapes, ui.c.scale) };
        }
        more
    }

    unsafe fn apply_region(&self, shapes: &[(Rect, f32)], s: f32) {
        unsafe {
            if shapes.is_empty() {
                SetWindowRgn(self.hwnd, None, false);
                return;
            }
            let all = CreateRectRgn(0, 0, 0, 0);
            for (r, k) in shapes {
                let (x0, y0) = ((r.x * s).floor() as i32, (r.y * s).floor() as i32);
                let (x1, y1) = ((r.right() * s).ceil() as i32 + 1, (r.bottom() * s).ceil() as i32 + 1);
                let k = (k * s * 2.0) as i32;
                let one = if k > 0 { CreateRoundRectRgn(x0, y0, x1, y1, k, k) } else { CreateRectRgn(x0, y0, x1, y1) };
                CombineRgn(Some(all), Some(all), Some(one), RGN_OR);
                let _ = DeleteObject(one.into());
            }
            SetWindowRgn(self.hwnd, Some(all), false); // the window owns the region now
        }
    }

    fn push(&self, e: Event) {
        if self.closing.get() {
            return;
        }
        self.queue.borrow_mut().push(e);
        self.dirty.set(true);
    }

    unsafe fn handle(&self, msg: u32, w: WPARAM, l: LPARAM) -> Option<isize> {
        if let Ok(mut v) = self.view.try_borrow_mut()
            && let Some(r) = v.message(self, msg, w, l)
        {
            return Some(r);
        }
        let s = self.scale();
        let point = |l: LPARAM| ((l.0 & 0xFFFF) as i16 as f32 / s, ((l.0 >> 16) & 0xFFFF) as i16 as f32 / s);
        let button = |b: Button, down: bool| unsafe {
            let (x, y) = point(l);
            self.push(Event::Move(x, y));
            self.push(if down { Event::Down(b) } else { Event::Up(b) });
            if down {
                SetCapture(self.hwnd);
            } else {
                let _ = ReleaseCapture();
            }
            Some(0)
        };
        unsafe {
            match msg {
                WM_MOUSEMOVE => {
                    if !self.tracking.replace(true) {
                        let mut t = TRACKMOUSEEVENT {
                            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: self.hwnd,
                            dwHoverTime: 0,
                        };
                        let _ = TrackMouseEvent(&mut t);
                    }
                    let (x, y) = point(l);
                    // Several moves between two frames count as one.
                    let mut q = self.queue.borrow_mut();
                    if let Some(Event::Move(..)) = q.last() {
                        q.pop();
                    }
                    q.push(Event::Move(x, y));
                    self.dirty.set(true);
                    Some(0)
                }
                WM_MOUSELEAVE => {
                    self.tracking.set(false);
                    self.push(Event::Leave);
                    Some(0)
                }
                WM_LBUTTONDOWN => button(Button::Left, true),
                WM_LBUTTONUP => button(Button::Left, false),
                WM_LBUTTONDBLCLK => {
                    button(Button::Left, true);
                    self.push(Event::Double);
                    Some(0)
                }
                WM_RBUTTONDOWN => button(Button::Right, true),
                WM_RBUTTONUP => button(Button::Right, false),
                WM_MBUTTONDOWN => button(Button::Middle, true),
                WM_MBUTTONUP => button(Button::Middle, false),
                WM_MOUSEWHEEL => {
                    self.push(Event::Wheel(((w.0 >> 16) & 0xFFFF) as i16 as f32 / 120.0));
                    Some(0)
                }
                WM_KEYDOWN | WM_SYSKEYDOWN => {
                    let on = |k: VIRTUAL_KEY| GetKeyState(k.0 as i32) < 0;
                    self.push(Event::Key(w.0 as u16, on(VK_CONTROL), on(VK_SHIFT), on(VK_MENU)));
                    (msg == WM_KEYDOWN).then_some(0)
                }
                WM_CHAR => {
                    if let Some(c) = char::from_u32(w.0 as u32).filter(|c| !c.is_control()) {
                        self.push(Event::Char(c));
                    }
                    Some(0)
                }
                WM_SETFOCUS | WM_KILLFOCUS => {
                    self.push(Event::Focus(msg == WM_SETFOCUS));
                    None
                }
                WM_DROPFILES => {
                    let d = HDROP(w.0 as _);
                    let n = DragQueryFileW(d, u32::MAX, None);
                    let files = (0..n)
                        .map(|i| {
                            let mut b = vec![0u16; DragQueryFileW(d, i, None) as usize + 1];
                            let n = DragQueryFileW(d, i, Some(&mut b)) as usize;
                            String::from_utf16_lossy(&b[..n]).into()
                        })
                        .collect();
                    DragFinish(d);
                    self.push(Event::Drop(files));
                    Some(0)
                }
                WM_SETCURSOR if (l.0 & 0xFFFF) as u32 == HTCLIENT => {
                    let hand = self.ui.try_borrow().is_ok_and(|u| u.hand);
                    SetCursor(LoadCursorW(None, if hand { IDC_HAND } else { IDC_ARROW }).ok());
                    Some(1)
                }
                WM_MOUSEACTIVATE if matches!(self.kind, Kind::Overlay { activate: false, .. }) => Some(MA_NOACTIVATE as isize),
                WM_PAINT => {
                    // Not ValidateRect: a window that lets clicks through would be asked again for ever.
                    let mut ps = PAINTSTRUCT::default();
                    BeginPaint(self.hwnd, &mut ps);
                    let _ = EndPaint(self.hwnd, &ps);
                    self.dirty.set(true);
                    Some(0)
                }
                WM_ERASEBKGND => Some(1),
                WM_SIZE => {
                    if w.0 as u32 != SIZE_MINIMIZED && self.shown.get() {
                        self.render();
                    }
                    Some(0)
                }
                WM_DPICHANGED => {
                    let r = &*(l.0 as *const RECT);
                    let _ = SetWindowPos(self.hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
                    self.dirty.set(true);
                    Some(0)
                }
                // While a window is dragged or resized Windows runs its own loop: this timer keeps ours painting.
                WM_ENTERSIZEMOVE => {
                    SetTimer(Some(self.hwnd), 1, 15, None);
                    None
                }
                WM_EXITSIZEMOVE => {
                    let _ = KillTimer(Some(self.hwnd), 1);
                    None
                }
                WM_TIMER if w.0 == 1 => {
                    step();
                    Some(0)
                }
                WM_NCCALCSIZE if self.kind == Kind::App && w.0 != 0 => {
                    let p = &mut *(l.0 as *mut NCCALCSIZE_PARAMS);
                    let r = &mut p.rgrc[0];
                    let dpi = GetDpiForWindow(self.hwnd);
                    let b = GetSystemMetricsForDpi(SM_CXSIZEFRAME, dpi) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi);
                    r.left += b;
                    r.right -= b;
                    r.bottom -= b;
                    if IsZoomed(self.hwnd).as_bool() {
                        r.top += b;
                    }
                    Some(0)
                }
                WM_NCHITTEST if self.kind == Kind::App => {
                    let d = DefWindowProcW(self.hwnd, msg, w, l).0;
                    if d != HTCLIENT as isize {
                        return Some(d);
                    }
                    let mut p = POINT { x: (l.0 & 0xFFFF) as i16 as i32, y: ((l.0 >> 16) & 0xFFFF) as i16 as i32 };
                    let _ = ScreenToClient(self.hwnd, &mut p);
                    let (x, y) = (p.x as f32 / s, p.y as f32 / s);
                    if y < 6.0 && !IsZoomed(self.hwnd).as_bool() {
                        return Some(HTTOP as isize);
                    }
                    let free = self.ui.try_borrow().is_ok_and(|u| !u.busy_at(x, y));
                    Some(if self.caption.get().contains(x, y) && free { HTCAPTION as isize } else { HTCLIENT as isize })
                }
                WM_GETMINMAXINFO if self.min_size.get().0 > 0.0 => {
                    let m = &mut *(l.0 as *mut MINMAXINFO);
                    let (w, h) = self.min_size.get();
                    m.ptMinTrackSize = POINT { x: (w * s) as i32, y: (h * s) as i32 };
                    Some(0)
                }
                WM_CLOSE => {
                    let ok = self.view.try_borrow_mut().is_ok_and(|mut v| v.close(self));
                    if ok {
                        let _ = DestroyWindow(self.hwnd);
                    }
                    Some(0)
                }
                WM_DESTROY => {
                    self.shown.set(false);
                    LOOP.with(|lp| lp.windows.borrow_mut().retain(|x| x.hwnd != self.hwnd));
                    None
                }
                _ => None,
            }
        }
    }

    pub fn accept_files(&self) {
        unsafe { DragAcceptFiles(self.hwnd, true) };
    }

    pub fn gpu(&self) -> &Rc<Gpu> {
        &self.gpu
    }
}

unsafe fn client(hwnd: HWND) -> (u32, u32) {
    let mut r = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut r);
    }
    ((r.right - r.left).max(1) as u32, (r.bottom - r.top).max(1) as u32)
}

fn find(hwnd: HWND) -> Option<Rc<Window>> {
    LOOP.with(|l| l.windows.borrow().iter().find(|w| w.hwnd == hwnd).cloned())
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if let Some(win) = find(hwnd)
            && let Some(r) = win.handle(msg, w, l)
        {
            return LRESULT(r);
        }
        // Before the window is registered, only the frame matters.
        if msg == WM_ERASEBKGND {
            return LRESULT(1);
        }
        DefWindowProcW(hwnd, msg, w, l)
    }
}

/// Brings a window to the front with the keyboard.
pub fn front(h: HWND) {
    unsafe {
        if !SetForegroundWindow(h).as_bool() || GetForegroundWindow() != h {
            SwitchToThisWindow(h, true);
        }
        // Windows' own panels (network and volume, or notices) do not let go by themselves, and the keys would go on
        // reaching them. The shortcut that opens each one closes it; Escape is never sent: other programs listen to it.
        if GetForegroundWindow() != h && is_panel(GetForegroundWindow()) {
            let mut c = [0u16; 32];
            let n = GetClassNameW(GetForegroundWindow(), &mut c) as usize;
            let letter = if String::from_utf16_lossy(&c[..n]) == "ControlCenterWindow" { VK_A } else { VK_N };
            let k = |v, up| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: v, dwFlags: if up { KEYEVENTF_KEYUP } else { Default::default() }, ..Default::default() } } };
            SendInput(&[k(VK_LWIN, false), k(letter, false), k(letter, true), k(VK_LWIN, true)], size_of::<INPUT>() as i32);
            for _ in 0..25 {
                std::thread::sleep(std::time::Duration::from_millis(10));
                if !is_panel(GetForegroundWindow()) {
                    break;
                }
            }
            let _ = SetForegroundWindow(h);
        }
    }
}

fn is_panel(h: HWND) -> bool {
    unsafe {
        let (mut pid, mut n, mut b) = (0, 260, [0u16; 260]);
        GetWindowThreadProcessId(h, Some(&mut pid));
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return false };
        let _ = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, windows_core::PWSTR(b.as_mut_ptr()), &mut n);
        let _ = CloseHandle(p);
        let name = String::from_utf16_lossy(&b[..n as usize]).to_lowercase();
        name.ends_with("\\shellhost.exe") || name.ends_with("\\shellexperiencehost.exe")
    }
}

pub fn quit() {
    unsafe { PostQuitMessage(0) };
}

/// The visible parts of our overlay windows, in screen pixels.
pub fn shapes() -> Vec<Rect> {
    LOOP.with(|l| {
        l.windows
            .borrow()
            .iter()
            .filter(|w| w.is_shown())
            .flat_map(|w| {
                let (o, s) = (w.rect(), w.scale());
                w.region.borrow().iter().map(|(r, _)| rect(o.x + r.x * s, o.y + r.y * s, r.w * s, r.h * s)).collect::<Vec<_>>()
            })
            .collect()
    })
}

/// Ends the process at once. Letting go of Windows' media services one by one can hang, and there is nothing left to save.
pub fn exit() -> ! {
    use std::io::Write;
    let _ = std::io::stdout().flush();
    unsafe {
        let _ = TerminateProcess(GetCurrentProcess(), 0);
    }
    unreachable!()
}

/// Paints whatever is due. Returns whether something is moving, and how long the loop may sleep.
fn step() -> (bool, Duration) {
    // Taken out first: in the `for` itself the list would stay locked, and a task that posts another would wait forever.
    let tasks = std::mem::take(&mut *TASKS.lock().unwrap());
    for t in tasks {
        t();
    }
    LOOP.with(|l| {
        let now = Instant::now();
        let mut sleep = Duration::from_secs(60);
        let due: Vec<_> = {
            let mut t = l.timers.borrow_mut();
            let ids: Vec<u64> = t.iter().filter(|(_, x)| x.0 <= now).map(|x| *x.0).collect();
            ids.iter()
                .map(|id| {
                    let f = t[id].2.clone();
                    match t[id].1 {
                        Some(d) => t.get_mut(id).unwrap().0 = now + d,
                        None => {
                            t.remove(id);
                        }
                    }
                    f
                })
                .collect()
        };
        for f in due {
            f();
        }
        let mut moving = false;
        let mut ticks = std::mem::take(&mut *l.ticks.borrow_mut());
        ticks.retain_mut(|f| match f() {
            Some(s) => {
                if s <= 0.0 {
                    moving = true;
                } else {
                    sleep = sleep.min(Duration::from_secs_f32(s.min(60.0)));
                }
                true
            }
            None => false,
        });
        let mut now_ticks = l.ticks.borrow_mut();
        ticks.append(&mut now_ticks);
        *now_ticks = ticks;
        drop(now_ticks);

        let windows = l.windows.borrow().clone();
        for w in windows {
            if !w.shown.get() || w.resting.get() {
                continue;
            }
            let woke = w.wake.get().is_some_and(|t| t <= Instant::now());
            if w.dirty.get() || w.animating.get() || woke {
                w.render();
            }
            moving |= w.animating.get() || w.dirty.get();
            if let Some(t) = w.wake.get() {
                sleep = sleep.min(t.saturating_duration_since(Instant::now()));
            }
        }
        if let Some(t) = l.timers.borrow().values().map(|t| t.0).min() {
            sleep = sleep.min(t.saturating_duration_since(Instant::now()));
        }
        (moving, sleep)
    })
}

/// Runs until `quit`.
pub fn run() {
    unsafe {
        THREAD.store(GetCurrentThreadId(), Ordering::Relaxed);
        // Plain waits are only good to 15 ms: a precise timer keeps 24 and 30 fps pictures smooth.
        let alarm = CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0).ok();
        let mut m = MSG::default();
        loop {
            // By turns: however many messages come, timers and painting get theirs.
            for _ in 0..256 {
                if !PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                    break;
                }
                if m.message == WM_QUIT {
                    return;
                }
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
            let (moving, sleep) = step();
            if moving {
                // Wait for the screen; with the display off it returns at once, so never spin.
                let t = Instant::now();
                let _ = DwmFlush();
                if t.elapsed() < Duration::from_millis(1) {
                    std::thread::sleep(Duration::from_millis(7));
                }
            } else if !sleep.is_zero() {
                match alarm {
                    Some(a) if sleep < Duration::from_millis(500) => {
                        let _ = SetWaitableTimer(a, &-(sleep.as_nanos() as i64 / 100), 0, None, None, false);
                        MsgWaitForMultipleObjectsEx(Some(&[a]), INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
                    }
                    _ => {
                        let ms = sleep.as_millis().min(60_000) as u32 + 1;
                        MsgWaitForMultipleObjectsEx(None, ms, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
                    }
                }
            }
        }
    }
}

#[test]
fn a_task_can_post_another() {
    static DONE: AtomicU32 = AtomicU32::new(0);
    post(|| post(|| { DONE.fetch_add(1, Ordering::Relaxed); }));
    std::thread::spawn(|| {
        step();
        step();
    });
    for _ in 0..200 {
        if DONE.load(Ordering::Relaxed) == 1 {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("the second task never ran");
}
