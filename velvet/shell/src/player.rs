//! Our own player, for the song lists of the island. Windows sees it like any other: media keys work and it shows
//! in the bar, the control centre and the island through `sys::music`.
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use velvet_gfx::video::Sound;
use velvet_gfx::window::{self, post};
use windows::Foundation::TypedEventHandler;
use windows::Media::*;
use windows::Storage::StorageFile;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::WinRT::ISystemMediaTransportControlsInterop;
use windows_core::HSTRING;

pub const SONGS: &[&str] = &["mp3", "m4a", "aac", "flac", "wav", "ogg", "opus", "wma", "webm"];

#[derive(Default)]
struct Player {
    /// Which list it comes from.
    list: String,
    songs: Rc<Vec<PathBuf>>,
    at: usize,
    sound: Option<Sound>,
    failed: usize,
    controls: Option<SystemMediaTransportControls>,
}

thread_local! {
    static P: RefCell<Player> = Default::default();
    static CHANGED: RefCell<Option<Rc<dyn Fn()>>> = const { RefCell::new(None) };
}

pub fn on_change(f: impl Fn() + 'static) {
    CHANGED.with(|c| *c.borrow_mut() = Some(Rc::new(f)));
}

fn tell() {
    if let Some(f) = CHANGED.with(|c| c.borrow().clone()) {
        f();
    }
}

/// Windows ties its media keys to a window of ours.
pub fn attach(h: HWND) {
    let make = || -> windows_core::Result<SystemMediaTransportControls> {
        let c: SystemMediaTransportControls = unsafe { windows_core::factory::<SystemMediaTransportControls, ISystemMediaTransportControlsInterop>()?.GetForWindow(h)? };
        c.SetIsPlayEnabled(true)?;
        c.SetIsPauseEnabled(true)?;
        c.SetIsNextEnabled(true)?;
        c.SetIsPreviousEnabled(true)?;
        c.SetIsStopEnabled(true)?;
        c.SetIsEnabled(false)?;
        c.ButtonPressed(&TypedEventHandler::new(|_, a: windows_core::Ref<SystemMediaTransportControlsButtonPressedEventArgs>| {
            if let Some(b) = a.as_ref().and_then(|a| a.Button().ok()) {
                post(move || match b {
                    SystemMediaTransportControlsButton::Play => pause(false),
                    SystemMediaTransportControlsButton::Pause => pause(true),
                    SystemMediaTransportControlsButton::Next => step(1),
                    SystemMediaTransportControlsButton::Previous => step(-1),
                    SystemMediaTransportControlsButton::Stop => stop(),
                    _ => {}
                });
            }
            Ok(())
        }))?;
        Ok(c)
    };
    match make() {
        Ok(c) => P.with(|p| p.borrow_mut().controls = Some(c)),
        Err(e) => crate::log(&format!("teclas multimedia: {e}")),
    }
}

/// The songs inside a folder and those below, by name.
pub fn songs_in(folder: &Path) -> Vec<PathBuf> {
    let (mut out, mut todo) = (vec![], vec![folder.to_path_buf()]);
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                todo.push(p);
            } else if p.extension().is_some_and(|x| SONGS.contains(&x.to_string_lossy().to_lowercase().as_str())) {
                out.push(p);
            }
        }
        if out.len() > 2000 {
            break;
        }
    }
    out.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()));
    out
}

pub fn play(list: &str, songs: Rc<Vec<PathBuf>>, at: usize) {
    if songs.is_empty() {
        return;
    }
    let at = at % songs.len();
    let sound = Sound::open(&songs[at], || check()).map_err(|e| crate::log(&format!("canción: {e}"))).ok();
    P.with(|p| {
        let mut p = p.borrow_mut();
        p.sound = sound;
        (p.list, p.songs, p.at) = (list.into(), songs.clone(), at);
        if let Some(c) = p.controls.clone() {
            let file = songs[at].to_string_lossy().into_owned();
            crate::sys::spawn(move || {
                let go = || -> windows_core::Result<()> {
                    let d = c.DisplayUpdater()?;
                    let f = StorageFile::GetFileFromPathAsync(&HSTRING::from(&file))?.join()?;
                    // Title, artist and cover as they are inside the file.
                    let ok = d.CopyFromFileAsync(MediaPlaybackType::Music, &f)?.join()?;
                    if !ok || d.MusicProperties()?.Title()?.is_empty() {
                        d.SetType(MediaPlaybackType::Music)?;
                        d.MusicProperties()?.SetTitle(&HSTRING::from(name(Path::new(&file))))?;
                    }
                    d.Update()?;
                    c.SetPlaybackStatus(MediaPlaybackStatus::Playing)?;
                    c.SetIsEnabled(true)
                };
                let _ = go();
            });
        }
    });
    tell();
}

pub fn name(p: &Path) -> String {
    p.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}

/// It loaded, ended or failed.
fn check() {
    let (ended, failed) = P.with(|p| p.borrow().sound.as_ref().map_or((false, false), |s| (s.ended(), s.failed())));
    if failed {
        // Skip what cannot be played, but not for ever.
        let give_up = P.with(|p| {
            let mut p = p.borrow_mut();
            p.failed += 1;
            p.failed >= p.songs.len()
        });
        if give_up { stop() } else { window::timer(0, false, || step(1)); }
    } else if ended {
        window::timer(0, false, || step(1));
    } else {
        P.with(|p| p.borrow_mut().failed = 0);
        tell();
    }
}

pub fn step(by: isize) {
    let (l, s, a) = P.with(|p| {
        let p = p.borrow();
        (p.list.clone(), p.songs.clone(), p.at)
    });
    if !s.is_empty() {
        play(&l, s.clone(), (a as isize + by).rem_euclid(s.len() as isize) as usize);
    }
}

pub fn pause(on: bool) {
    P.with(|p| {
        let p = p.borrow();
        if let Some(s) = &p.sound {
            s.play(!on);
        }
        if let Some(c) = &p.controls {
            let _ = c.SetPlaybackStatus(if on { MediaPlaybackStatus::Paused } else { MediaPlaybackStatus::Playing });
        }
    });
    tell();
}

pub fn stop() {
    P.with(|p| {
        let mut p = p.borrow_mut();
        let controls = p.controls.take();
        *p = Player { controls, ..Default::default() };
        if let Some(c) = &p.controls {
            let _ = c.SetPlaybackStatus(MediaPlaybackStatus::Closed);
            let _ = c.SetIsEnabled(false);
        }
    });
    tell();
}

pub fn seek(s: f64) {
    P.with(|p| {
        if let Some(x) = &p.borrow().sound {
            x.seek(s);
        }
    });
    tell();
}

pub struct Now {
    pub list: String,
    pub at: usize,
    pub name: String,
    pub playing: bool,
    pub position: f64,
    pub length: f64,
}

pub fn now() -> Option<Now> {
    P.with(|p| {
        let p = p.borrow();
        let s = p.sound.as_ref()?;
        Some(Now { list: p.list.clone(), at: p.at, name: name(&p.songs[p.at]), playing: s.playing(), position: s.position(), length: s.length() })
    })
}
