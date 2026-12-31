//! Volume, and the spectrum of what is playing.
use crate::world::{self, Topic};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use velvet_gfx::window::post;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::Endpoints::*;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows_core::{GUID, HSTRING, Interface, PCWSTR, Result, implement};

#[implement(IAudioEndpointVolumeCallback)]
struct OnVolume;
impl IAudioEndpointVolumeCallback_Impl for OnVolume_Impl {
    fn OnNotify(&self, _: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> Result<()> {
        post(read);
        Ok(())
    }
}

#[implement(IMMNotificationClient)]
struct OnDevice;
impl IMMNotificationClient_Impl for OnDevice_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> Result<()> {
        Ok(())
    }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> Result<()> {
        Ok(())
    }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> Result<()> {
        Ok(())
    }
    fn OnDefaultDeviceChanged(&self, flow: EDataFlow, role: ERole, _: &PCWSTR) -> Result<()> {
        if flow == eRender && role == eMultimedia {
            post(bind);
        }
        Ok(())
    }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> Result<()> {
        Ok(())
    }
}

#[derive(Default)]
struct State {
    list: Option<IMMDeviceEnumerator>,
    _device: Option<IMMNotificationClient>,
    volume: Option<(IAudioEndpointVolume, IAudioEndpointVolumeCallback)>,
}

thread_local! {
    static STATE: RefCell<State> = Default::default();
}

pub fn enumerator() -> Result<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

pub fn start() {
    if let Ok(e) = enumerator() {
        let c: IMMNotificationClient = OnDevice.into();
        unsafe {
            let _ = e.RegisterEndpointNotificationCallback(&c);
        }
        STATE.with(|s| *s.borrow_mut() = State { list: Some(e), _device: Some(c), volume: None });
    }
    bind();
}

/// Follows the default output.
fn bind() {
    STATE.with(|s| unsafe {
        let mut s = s.borrow_mut();
        if let Some((v, c)) = s.volume.take() {
            let _ = v.UnregisterControlChangeNotify(&c);
        }
        let v = s.list.as_ref().and_then(|l| l.GetDefaultAudioEndpoint(eRender, eMultimedia).ok()).and_then(|d| d.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None).ok());
        if let Some(v) = v {
            let c: IAudioEndpointVolumeCallback = OnVolume.into();
            let _ = v.RegisterControlChangeNotify(&c);
            s.volume = Some((v, c));
        }
    });
    read();
    // The spectrum follows the output too.
    GENERATION.fetch_add(1, Ordering::Relaxed);
}

fn read() {
    let now = STATE.with(|s| unsafe {
        let s = s.borrow();
        let v = &s.volume.as_ref()?.0;
        Some((v.GetMasterVolumeLevelScalar().ok()?, v.GetMute().ok()?.as_bool()))
    });
    if let Some((v, m)) = now {
        world::update(Topic::Volume, |d| (d.pc.volume, d.pc.muted) = (v, m));
    }
}

pub fn set_volume(v: f32) {
    STATE.with(|s| unsafe {
        if let Some((e, _)) = &s.borrow().volume {
            let _ = e.SetMasterVolumeLevelScalar(v.clamp(0.0, 1.0), std::ptr::null());
            if v > 0.0 {
                let _ = e.SetMute(false, std::ptr::null());
            }
        }
    });
}

pub fn set_mute(m: bool) {
    STATE.with(|s| unsafe {
        if let Some((e, _)) = &s.borrow().volume {
            let _ = e.SetMute(m, std::ptr::null());
        }
    });
}

/// The outputs there are: (id, name).
pub fn outputs() -> Vec<(String, String)> {
    let r = || -> Result<Vec<(String, String)>> {
        unsafe {
            let all = enumerator()?.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
            (0..all.GetCount()?)
                .map(|i| {
                    let d = all.Item(i)?;
                    let p = d.OpenPropertyStore(STGM_READ)?;
                    Ok((d.GetId()?.to_string().unwrap_or_default(), p.GetValue(&PKEY_Device_FriendlyName)?.to_string()))
                })
                .collect()
        }
    };
    r().unwrap_or_default()
}

/// An app that has sound open.
#[derive(Clone, Debug)]
pub struct Session {
    pub pid: u32,
    pub volume: f32,
    pub muted: bool,
    pub peak: f32,
}

fn each_session(mut f: impl FnMut(u32, &IAudioSessionControl2)) -> Result<()> {
    unsafe {
        let m: IAudioSessionManager2 = enumerator()?.GetDefaultAudioEndpoint(eRender, eMultimedia)?.Activate(CLSCTX_ALL, None)?;
        let list = m.GetSessionEnumerator()?;
        for i in 0..list.GetCount()? {
            let c: IAudioSessionControl2 = list.GetSession(i)?.cast()?;
            let pid = c.GetProcessId().unwrap_or(0);
            if pid != 0 && c.GetState()? != AudioSessionStateExpired {
                f(pid, &c);
            }
        }
        Ok(())
    }
}

pub fn sessions() -> Vec<Session> {
    let mut v: Vec<Session> = vec![];
    let _ = each_session(|pid, c| unsafe {
        if pid == GetCurrentProcessId() || v.iter().any(|s| s.pid == pid) {
            return;
        }
        let Ok(s) = c.cast::<ISimpleAudioVolume>() else { return };
        let peak = c.cast::<IAudioMeterInformation>().and_then(|m| m.GetPeakValue()).unwrap_or(0.0);
        v.push(Session { pid, volume: s.GetMasterVolume().unwrap_or(1.0), muted: s.GetMute().is_ok_and(|m| m.as_bool()), peak });
    });
    v
}

pub fn set_session_volume(pid: u32, v: f32) {
    let _ = each_session(|p, c| unsafe {
        if p == pid
            && let Ok(s) = c.cast::<ISimpleAudioVolume>()
        {
            let _ = s.SetMasterVolume(v.clamp(0.0, 1.0), std::ptr::null());
            let _ = s.SetMute(v <= 0.0, std::ptr::null());
        }
    });
}

// ---------- Spectrum ----------

pub const BANDS: usize = 64;
const N: usize = 2048;
static GENERATION: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static WANTED: AtomicBool = AtomicBool::new(false);
static RUNNING: AtomicBool = AtomicBool::new(false);

/// Captures only while something shows the spectrum and there is music.
pub fn listen() {
    let on = world::needed(Topic::Bands) && world::read(|d| d.music.playing);
    WANTED.store(on, Ordering::Relaxed);
    if on && !RUNNING.swap(true, Ordering::Relaxed) {
        let device = velvet_core::settings::Settings::load().audio_device.filter(|d| !d.is_empty());
        super::spawn(move || {
            while WANTED.load(Ordering::Relaxed) {
                if capture(device.as_deref()).is_err() {
                    std::thread::sleep(Duration::from_secs(2));
                }
            }
            RUNNING.store(false, Ordering::Relaxed);
            post(|| {
                world::update(Topic::Bands, |d| d.bands.fill(0.0));
                // Asked again while it was closing.
                if WANTED.load(Ordering::Relaxed) {
                    listen();
                }
            });
        });
    }
}

fn capture(device: Option<&str>) -> Result<()> {
    unsafe {
        let generation = GENERATION.load(Ordering::Relaxed);
        let list = enumerator()?;
        let dev = match device.and_then(|d| list.GetDevice(&HSTRING::from(d)).ok()) {
            Some(d) => d,
            None => list.GetDefaultAudioEndpoint(eRender, eMultimedia)?,
        };
        let client: IAudioClient = dev.Activate(CLSCTX_ALL, None)?;
        let fmt = client.GetMixFormat()?;
        let (channels, rate) = ((*fmt).nChannels as usize, (*fmt).nSamplesPerSec as f32);
        // The shared mixer always works in 32-bit float.
        let r = client.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, 2_000_000, 0, fmt, None);
        CoTaskMemFree(Some(fmt as _));
        r?;
        let cap: IAudioCaptureClient = client.GetService()?;
        client.Start()?;
        let mut ring = vec![0f32; N];
        let mut bands = vec![0f32; BANDS];
        let mut top = 0.02f32;
        let mut last = Instant::now();
        while WANTED.load(Ordering::Relaxed) && GENERATION.load(Ordering::Relaxed) == generation {
            std::thread::sleep(Duration::from_millis(30));
            let mut got = false;
            while cap.GetNextPacketSize()? > 0 {
                let (mut data, mut frames, mut flags) = (std::ptr::null_mut(), 0, 0);
                cap.GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
                let n = frames as usize;
                if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 == 0 && channels > 0 {
                    let s = std::slice::from_raw_parts(data as *const f32, n * channels);
                    ring.extend(s.chunks_exact(channels).map(|c| c.iter().sum::<f32>() / channels as f32));
                } else {
                    ring.extend(std::iter::repeat_n(0.0, n));
                }
                got = true;
                cap.ReleaseBuffer(frames)?;
            }
            if !got {
                // Silence sends nothing: let the bars fall.
                ring.extend(std::iter::repeat_n(0.0, (rate * last.elapsed().as_secs_f32()) as usize));
            }
            let dt = last.elapsed().as_secs_f32();
            last = Instant::now();
            let cut = ring.len().saturating_sub(N);
            ring.drain(..cut);
            spectrum(&ring, rate, dt, &mut top, &mut bands);
            let b = bands.clone();
            post(move || world::update(Topic::Bands, |d| d.bands = b));
        }
        client.Stop()
    }
}

/// Bars from low to high notes, scaled to how loud the music has been lately; quick to rise, slow to fall.
fn spectrum(samples: &[f32], rate: f32, dt: f32, top: &mut f32, bands: &mut [f32]) {
    let mut re: Vec<f32> = samples
        .iter()
        .enumerate()
        .map(|(i, s)| s * (0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / N as f32).cos()))
        .collect();
    re.resize(N, 0.0);
    let mut im = vec![0.0; N];
    fft(&mut re, &mut im);
    let count = bands.len() as f32;
    let raw: Vec<f32> = (0..bands.len())
        .map(|i| {
            let f = |k: f32| 45.0 * (15000.0f32 / 45.0).powf(k / count);
            let (a, b) = ((f(i as f32) * N as f32 / rate) as usize, (f(i as f32 + 1.0) * N as f32 / rate) as usize);
            let a = a.clamp(1, N / 2 - 1);
            let peak = (a..b.clamp(a + 1, N / 2)).map(|k| re[k].hypot(im[k])).fold(0.0, f32::max) / N as f32 * 4.0;
            // High notes carry less energy.
            peak * (0.6 + 2.2 * i as f32 / count)
        })
        .collect();
    let loud = raw.iter().cloned().fold(0.0, f32::max);
    *top = (*top * (1.0 - 0.25 * dt)).max(loud).max(0.02);
    for (b, r) in bands.iter_mut().zip(raw) {
        let v = (r / *top).powf(0.6).min(1.0);
        *b = if v > *b { *b + (v - *b) * 0.7 } else { (*b - dt * 1.9).max(v) };
    }
}

fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let a = -std::f32::consts::TAU / len as f32;
        for s in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let (c, d) = ((a * k as f32).cos(), (a * k as f32).sin());
                let (p, q) = (s + k, s + k + len / 2);
                let (x, y) = (re[q] * c - im[q] * d, re[q] * d + im[q] * c);
                (re[q], im[q]) = (re[p] - x, im[p] - y);
                re[p] += x;
                im[p] += y;
            }
        }
        len *= 2;
    }
}

#[allow(unused)]
const NO_CONTEXT: GUID = GUID::zeroed();

#[test]
fn a_pure_tone_lights_one_place() {
    let tone: Vec<f32> = (0..N).map(|i| (std::f32::consts::TAU * 1000.0 * i as f32 / 48000.0).sin() * 0.5).collect();
    let (mut top, mut b) = (0.02, vec![0.0; BANDS]);
    for _ in 0..20 {
        spectrum(&tone, 48000.0, 0.03, &mut top, &mut b);
    }
    let best = b.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap().0;
    let f = 45.0 * (15000.0f32 / 45.0).powf((best as f32 + 0.5) / BANDS as f32);
    assert!((850.0..1150.0).contains(&f), "{f}");
    assert!(b[best] > 0.95 && b[5] < 0.2);
}
