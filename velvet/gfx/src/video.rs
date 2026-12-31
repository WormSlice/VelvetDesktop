//! Moving pictures: video through Windows' own Media Foundation (decoded by the GPU) and GIF through WIC.
use crate::{Gpu, Image, Result, image::Pixels};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::Once;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, sync_channel};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{GENERIC_READ, RECT};
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows_core::{BSTR, HSTRING, Interface, implement};

const READY: u32 = 1;
const FAILED: u32 = 2;
const ENDED: u32 = 3;

#[implement(IMFMediaEngineNotify)]
struct Notify(Arc<AtomicU32>, fn());

impl IMFMediaEngineNotify_Impl for Notify_Impl {
    fn EventNotify(&self, event: u32, _: usize, _: u32) -> Result<()> {
        match MF_MEDIA_ENGINE_EVENT(event as i32) {
            MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA => self.0.store(READY, Ordering::Relaxed),
            MF_MEDIA_ENGINE_EVENT_ERROR => self.0.store(FAILED, Ordering::Relaxed),
            MF_MEDIA_ENGINE_EVENT_ENDED => self.0.store(ENDED, Ordering::Relaxed),
            _ => return Ok(()),
        }
        crate::window::post(self.1);
        Ok(())
    }
}

fn ready() {
    static START: Once = Once::new();
    START.call_once(|| unsafe {
        let _ = MFStartup(MF_VERSION, MFSTARTUP_FULL);
    });
}

/// A song.
pub struct Sound {
    engine: IMFMediaEngine,
    state: Arc<AtomicU32>,
}

impl Sound {
    /// Starts playing. `changed` runs on the interface thread when it loads, ends or fails.
    pub fn open(path: &Path, changed: fn()) -> Result<Sound> {
        ready();
        unsafe {
            let state = Arc::new(AtomicU32::new(0));
            let notify: IMFMediaEngineNotify = Notify(state.clone(), changed).into();
            let mut a = None;
            MFCreateAttributes(&mut a, 1)?;
            let a = a.unwrap();
            a.SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &notify)?;
            let factory: IMFMediaEngineClassFactory = CoCreateInstance(&CLSID_MFMediaEngineClassFactory, None, CLSCTX_INPROC_SERVER)?;
            let engine = factory.CreateInstance(MF_MEDIA_ENGINE_AUDIOONLY.0 as u32, &a)?;
            engine.SetSource(&BSTR::from(path.to_string_lossy().as_ref()))?;
            engine.Play()?;
            Ok(Sound { engine, state })
        }
    }
    pub fn failed(&self) -> bool {
        self.state.load(Ordering::Relaxed) == FAILED
    }
    pub fn ended(&self) -> bool {
        self.state.load(Ordering::Relaxed) == ENDED
    }
    pub fn play(&self, on: bool) {
        unsafe {
            let _ = if on { self.engine.Play() } else { self.engine.Pause() };
        }
    }
    pub fn playing(&self) -> bool {
        unsafe { !self.engine.IsPaused().as_bool() && !self.engine.IsEnded().as_bool() }
    }
    /// Seconds.
    pub fn position(&self) -> f64 {
        unsafe { self.engine.GetCurrentTime() }
    }
    pub fn length(&self) -> f64 {
        let d = unsafe { self.engine.GetDuration() };
        if d.is_finite() { d } else { 0.0 }
    }
    pub fn seek(&self, s: f64) {
        unsafe {
            let _ = self.engine.SetCurrentTime(s);
        }
    }
}

impl Drop for Sound {
    fn drop(&mut self) {
        unsafe {
            let _ = self.engine.Shutdown();
        }
    }
}

pub struct Video {
    gpu: Rc<Gpu>,
    engine: IMFMediaEngineEx,
    state: Arc<AtomicU32>,
    _manager: IMFDXGIDeviceManager,
    pub tex: Option<ID3D11Texture2D>,
    max: u32,
    last_pts: i64,
    /// Seconds between frames, learned from the video.
    step: f32,
}

impl Video {
    /// Starts loading. `max` limits the longest side of the picture (no point in decoding 4K for a small screen).
    pub fn open(gpu: &Rc<Gpu>, path: &Path, max: u32, looped: bool) -> Result<Video> {
        ready();
        unsafe {
            let (mut token, mut manager) = (0, None);
            MFCreateDXGIDeviceManager(&mut token, &mut manager)?;
            let manager = manager.unwrap();
            manager.ResetDevice(&gpu.device, token)?;
            let state = Arc::new(AtomicU32::new(0));
            let notify: IMFMediaEngineNotify = Notify(state.clone(), || {}).into();
            let mut a = None;
            MFCreateAttributes(&mut a, 4)?;
            let a = a.unwrap();
            a.SetUnknown(&MF_MEDIA_ENGINE_DXGI_MANAGER, &manager)?;
            a.SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &notify)?;
            a.SetUINT32(&MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM.0 as u32)?;
            let factory: IMFMediaEngineClassFactory = CoCreateInstance(&CLSID_MFMediaEngineClassFactory, None, CLSCTX_INPROC_SERVER)?;
            let engine: IMFMediaEngineEx = factory.CreateInstance(0, &a)?.cast()?;
            engine.SetLoop(looped)?;
            engine.SetMuted(true)?;
            engine.SetSource(&BSTR::from(path.to_string_lossy().as_ref()))?;
            engine.Play()?;
            Ok(Video { gpu: gpu.clone(), engine, state, _manager: manager, tex: None, max, last_pts: -1, step: 1.0 / 30.0 })
        }
    }

    pub fn failed(&self) -> bool {
        self.state.load(Ordering::Relaxed) == FAILED
    }

    /// Takes the frame that is due, if there is a new one.
    pub fn tick(&mut self) -> bool {
        if self.state.load(Ordering::Relaxed) != READY {
            return false;
        }
        unsafe {
            let Ok(pts) = self.engine.OnVideoStreamTick() else { return false };
            // "No new frame" is not an error here: the time comes negative or repeated.
            if pts < 0 || pts == self.last_pts {
                return false;
            }
            if self.tex.is_none() {
                let (mut w, mut h) = (0, 0);
                if self.engine.GetNativeVideoSize(Some(&mut w), Some(&mut h)).is_err() || w == 0 {
                    return false;
                }
                let k = (self.max as f32 / w.max(h) as f32).min(1.0);
                self.tex = self.gpu.texture((w as f32 * k) as u32, (h as f32 * k) as u32, false).ok();
            }
            let Some(t) = &self.tex else { return false };
            let (w, h) = Gpu::size(t);
            let to = RECT { left: 0, top: 0, right: w as i32, bottom: h as i32 };
            if self.engine.TransferVideoFrame(t, None, &to, None).is_err() {
                return false;
            }
            let gap = (pts - self.last_pts) as f32 / 1e7;
            if (0.005..0.2).contains(&gap) {
                self.step = self.step * 0.8 + gap * 0.2;
            }
            self.last_pts = pts;
            true
        }
    }

    /// Seconds until it is worth asking for another frame.
    pub fn wait(&self) -> f32 {
        if self.tex.is_none() { 0.05 } else { self.step * 0.5 }
    }

    pub fn play(&self, on: bool) {
        unsafe {
            let _ = if on { self.engine.Play() } else { self.engine.Pause() };
        }
    }

    pub fn set_volume(&self, v: f32) {
        unsafe {
            let _ = self.engine.SetMuted(v <= 0.0);
            let _ = self.engine.SetVolume(v.clamp(0.0, 1.0) as f64);
        }
    }

    pub fn set_speed(&self, v: f32) {
        unsafe {
            let _ = self.engine.SetDefaultPlaybackRate(v as f64);
            let _ = self.engine.SetPlaybackRate(v as f64);
        }
    }

    /// Seconds.
    pub fn position(&self) -> f64 {
        unsafe { self.engine.GetCurrentTime() }
    }
    pub fn length(&self) -> f64 {
        unsafe { self.engine.GetDuration() }
    }
    pub fn seek(&self, s: f64) {
        unsafe {
            let _ = self.engine.SetCurrentTime(s);
        }
    }
}

impl Drop for Video {
    fn drop(&mut self) {
        unsafe {
            let _ = self.engine.Shutdown();
        }
    }
}

/// Frames of a GIF, decoded one ahead by a worker so long ones do not fill the memory.
pub struct Gif {
    frames: Receiver<(Pixels, f32)>,
    next: Option<(Pixels, f32)>,
    due: Instant,
    pub tex: Option<ID3D11Texture2D>,
    gpu: Rc<Gpu>,
}

impl Gif {
    pub fn open(gpu: &Rc<Gpu>, path: &Path) -> Gif {
        let (tx, rx) = sync_channel(2);
        let path = path.to_owned();
        std::thread::spawn(move || unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let _ = decode_gif(&path, |p, d| tx.send((p, d)).is_ok());
        });
        Gif { frames: rx, next: None, due: Instant::now(), tex: None, gpu: gpu.clone() }
    }

    pub fn tick(&mut self) -> bool {
        if self.next.is_none() {
            self.next = self.frames.try_recv().ok();
        }
        let now = Instant::now();
        if self.next.is_none() || now < self.due {
            return false;
        }
        let (p, delay) = self.next.take().unwrap();
        // After a pause it goes on from here instead of racing to catch up.
        let late = now - self.due;
        self.due = if late > Duration::from_millis(100) { now } else { self.due } + Duration::from_secs_f32(delay);
        if self.tex.is_none() {
            self.tex = self.gpu.texture(p.w, p.h, false).ok();
        }
        if let Some(t) = &self.tex {
            unsafe { self.gpu.ctx.UpdateSubresource(t, 0, None, p.data.as_ptr() as _, p.w * 4, 0) };
        }
        true
    }

    pub fn wait(&self) -> f32 {
        self.due.saturating_duration_since(Instant::now()).as_secs_f32().max(0.004)
    }
}

/// Decodes the frames over and over, joined on the full picture, until `out` returns false.
fn decode_gif(path: &Path, mut out: impl FnMut(Pixels, f32) -> bool) -> Result<()> {
    unsafe {
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let dec = wic.CreateDecoderFromFilename(&HSTRING::from(path.as_os_str()), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?;
        let num = |q: &IWICMetadataQueryReader, k: &str| -> Option<u32> {
            let mut v = PROPVARIANT::default();
            q.GetMetadataByName(&HSTRING::from(k), &mut v).ok()?;
            u32::try_from(&v).ok()
        };
        let count = dec.GetFrameCount()?;
        let q = dec.GetMetadataQueryReader().ok();
        let first = dec.GetFrame(0)?;
        let (mut w, mut h) = (0, 0);
        first.GetSize(&mut w, &mut h)?;
        let get = |k: &str| q.as_ref().and_then(|q| num(q, k));
        let (w, h) = (get("/logscrdesc/Width").unwrap_or(w).max(1), get("/logscrdesc/Height").unwrap_or(h).max(1));
        let mut page = vec![0u8; (w * h * 4) as usize];
        loop {
            page.fill(0);
            for i in 0..count {
                let f = dec.GetFrame(i)?;
                let q = f.GetMetadataQueryReader().ok();
                let get = |k: &str| q.as_ref().and_then(|q| num(q, k)).unwrap_or(0);
                let (x, y) = (get("/imgdesc/Left"), get("/imgdesc/Top"));
                let delay = get("/grctlext/Delay");
                let disposal = get("/grctlext/Disposal");
                let p = Pixels::from_frame(&wic, &f.into(), u32::MAX)?;
                let before = (disposal == 3).then(|| page.clone());
                let rows = p.h.min(h.saturating_sub(y));
                let cols = p.w.min(w.saturating_sub(x)) as usize;
                for r in 0..rows {
                    let from = &p.data[(r * p.w * 4) as usize..][..cols * 4];
                    let to = &mut page[((y + r) * w + x) as usize * 4..][..cols * 4];
                    for (a, b) in from.chunks_exact(4).zip(to.chunks_exact_mut(4)) {
                        if a[3] != 0 {
                            b.copy_from_slice(a);
                        }
                    }
                }
                // Browsers show frames without a delay for a tenth of a second.
                let secs = if delay < 2 { 0.1 } else { delay as f32 / 100.0 };
                if !out(Pixels { w, h, data: page.clone() }, secs) {
                    return Ok(());
                }
                match (disposal, before) {
                    (2, _) => {
                        for r in 0..rows {
                            page[((y + r) * w + x) as usize * 4..][..cols * 4].fill(0);
                        }
                    }
                    (3, Some(b)) => page = b,
                    _ => {}
                }
            }
            if count == 1 {
                return Ok(());
            }
        }
    }
}

/// One picture from the middle of a video, for thumbnails. Blocks up to `secs`.
pub fn poster(gpu: &Rc<Gpu>, path: &Path, max: u32, secs: f32) -> Option<Image> {
    let mut v = Video::open(gpu, path, max, false).ok()?;
    let t0 = Instant::now();
    let mut sought = false;
    while t0.elapsed().as_secs_f32() < secs && !v.failed() {
        if v.tick() {
            if sought || v.length() < 1.5 {
                return Image::wrap(gpu, v.tex.clone()?).ok();
            }
            v.seek((v.length() * 0.3).min(8.0));
            sought = true;
            std::thread::sleep(Duration::from_millis(120));
        }
        std::thread::sleep(Duration::from_millis(8));
    }
    None
}
