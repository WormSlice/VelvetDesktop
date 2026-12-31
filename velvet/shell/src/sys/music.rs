//! What is playing, from any app that tells Windows (Spotify, browsers, VLC...).
use super::audio;
use crate::world::{self, Topic};
use std::sync::OnceLock;
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::time::Duration;
use velvet_gfx::image::Pixels;
use velvet_gfx::window::post;
use velvet_gfx::{Color, Image};
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::*;
use windows::Storage::Streams::{Buffer, DataReader, InputStreamOptions};
use windows::Win32::Graphics::Imaging::{CLSID_WICImagingFactory, IWICImagingFactory};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows_core::Result;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cmd {
    Refresh,
    /// Another app took over.
    Session,
    Toggle,
    Next,
    Previous,
    /// Seconds.
    Seek(f64),
}

static TO: OnceLock<Sender<Cmd>> = OnceLock::new();

pub fn send(c: Cmd) {
    if let Some(t) = TO.get() {
        let _ = t.send(c);
    }
}

/// What goes from the worker to the interface.
struct Found {
    title: String,
    artist: String,
    album: String,
    app: String,
    playing: bool,
    position: f64,
    length: f64,
}

pub fn start() {
    let (tx, rx) = channel();
    if TO.set(tx).is_err() {
        return;
    }
    super::spawn(move || {
        // Windows' media service can hang: only this worker waits for it.
        let manager = loop {
            match GlobalSystemMediaTransportControlsSessionManager::RequestAsync().and_then(|o| o.join()) {
                Ok(m) => break m,
                Err(_) => std::thread::sleep(Duration::from_secs(15)),
            }
        };
        let _ = manager.CurrentSessionChanged(&TypedEventHandler::new(|_, _| {
            send(Cmd::Session);
            Ok(())
        }));
        let wic: Option<IWICImagingFactory> = unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok() };
        let mut session: Option<GlobalSystemMediaTransportControlsSession> = None;
        let mut cover = String::new();
        let mut cmd = Cmd::Session;
        loop {
            if cmd == Cmd::Session {
                session = pick(&manager);
                if let Some(s) = &session {
                    let _ = s.MediaPropertiesChanged(&TypedEventHandler::new(|_, _| {
                        send(Cmd::Refresh);
                        Ok(())
                    }));
                    let _ = s.PlaybackInfoChanged(&TypedEventHandler::new(|_, _| {
                        send(Cmd::Refresh);
                        Ok(())
                    }));
                    let _ = s.TimelinePropertiesChanged(&TypedEventHandler::new(|_, _| {
                        send(Cmd::Refresh);
                        Ok(())
                    }));
                }
            }
            if let Some(s) = &session {
                let _ = match cmd {
                    Cmd::Toggle => s.TryTogglePlayPauseAsync().map(drop),
                    Cmd::Next => s.TrySkipNextAsync().map(drop),
                    Cmd::Previous => s.TrySkipPreviousAsync().map(drop),
                    Cmd::Seek(t) => s.TryChangePlaybackPositionAsync((t * 1e7) as i64).map(drop),
                    _ => Ok(()),
                };
            }
            match session.as_ref().and_then(|s| read(s).ok()) {
                Some(f) => {
                    // The cover often arrives a little after the title: ask again until there is one.
                    let key = format!("{}|{}|{}", f.title, f.artist, f.album);
                    let art = (key != cover).then(|| session.as_ref().zip(wic.as_ref()).and_then(|(s, w)| art(s, w).ok()));
                    if matches!(art, Some(Some(_))) {
                        cover = key;
                    }
                    let missing = matches!(art, Some(None));
                    post(move || show(f, art));
                    if missing {
                        std::thread::sleep(Duration::from_millis(400));
                        if TRIES.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 4 != 3 {
                            send(Cmd::Refresh);
                        }
                    }
                }
                None => {
                    cover.clear();
                    post(|| {
                        world::update(Topic::Music, |d| d.music = Default::default());
                        audio::listen();
                    });
                }
            }
            cmd = match rx.recv_timeout(Duration::from_secs(30)) {
                Ok(c) => c,
                // Some players never tell that they closed.
                Err(RecvTimeoutError::Timeout) => Cmd::Session,
                Err(_) => return,
            };
            // Several notices of the same change count as one.
            if cmd == Cmd::Refresh {
                std::thread::sleep(Duration::from_millis(40));
                while let Ok(c) = rx.try_recv() {
                    cmd = c;
                    if c != Cmd::Refresh {
                        break;
                    }
                }
            }
        }
    });
}

static TRIES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

fn is_playing(s: &GlobalSystemMediaTransportControlsSession) -> bool {
    s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|p| p == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
}

/// The one that sounds; else the one Windows considers current.
fn pick(m: &GlobalSystemMediaTransportControlsSessionManager) -> Option<GlobalSystemMediaTransportControlsSession> {
    let current = m.GetCurrentSession().ok();
    if current.as_ref().is_some_and(is_playing) {
        return current;
    }
    m.GetSessions().ok().and_then(|l| l.into_iter().find(is_playing)).or(current)
}

fn read(s: &GlobalSystemMediaTransportControlsSession) -> Result<Found> {
    let p = s.TryGetMediaPropertiesAsync()?.join()?;
    let playing = is_playing(s);
    let secs = |t: windows::Foundation::TimeSpan| t.duration as f64 / 1e7;
    let (mut position, mut length) = (0.0, 0.0);
    if let Ok(t) = s.GetTimelineProperties() {
        let start = secs(t.StartTime()?);
        length = (secs(t.EndTime()?) - start).max(0.0);
        position = secs(t.Position()?) - start;
        // The player gives the position now and then: count from there.
        let at = t.LastUpdatedTime()?.universal_time;
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs_f64();
        let since = now - (at as f64 / 1e7 - 11_644_473_600.0);
        if playing && (0.0..86400.0).contains(&since) {
            position += since;
        }
    }
    Ok(Found {
        title: p.Title()?.to_string_lossy(),
        artist: p.Artist()?.to_string_lossy(),
        album: p.AlbumTitle()?.to_string_lossy(),
        app: s.SourceAppUserModelId()?.to_string_lossy(),
        playing,
        position: position.clamp(0.0, if length > 0.0 { length } else { f64::MAX }),
        length,
    })
}

fn art(s: &GlobalSystemMediaTransportControlsSession, wic: &IWICImagingFactory) -> Result<(Pixels, Color)> {
    let st = s.TryGetMediaPropertiesAsync()?.join()?.Thumbnail()?.OpenReadAsync()?.join()?;
    let n = st.Size()?.min(12 << 20) as u32;
    let b = st.ReadAsync(&Buffer::Create(n)?, n, InputStreamOptions::None)?.join()?;
    let r = DataReader::FromBuffer(&b)?;
    let mut bytes = vec![0u8; b.Length()? as usize];
    r.ReadBytes(&mut bytes)?;
    let p = Pixels::decode(wic, &bytes, 640)?;
    let accent = p.accent();
    Ok((p, accent))
}

fn show(f: Found, art: Option<Option<(Pixels, Color)>>) {
    let gpu = crate::gpu();
    world::update(Topic::Music, |d| {
        let m = &mut d.music;
        m.active = !f.title.is_empty();
        (m.title, m.artist, m.album, m.app) = (f.title, f.artist, f.album, f.app);
        (m.playing, m.position, m.length) = (f.playing, f.position, f.length);
        if let Some(a) = art {
            (m.cover, m.accent) = match a {
                Some((p, c)) => (Image::from_pixels(&gpu, &p).ok(), Some(c)),
                None => (None, None),
            };
        }
    });
    audio::listen();
}
