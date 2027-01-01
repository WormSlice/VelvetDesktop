//! The notifications of other programs, for the island and the panel of today.
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use velvet_gfx::image::Pixels;
use velvet_gfx::window::post;
use windows::Foundation::Size;
use windows::Storage::Streams::{Buffer, DataReader, InputStreamOptions};
use windows::UI::Notifications::Management::*;
use windows::UI::Notifications::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::*;
use windows_core::Result;

pub struct Note {
    pub app: String,
    /// To open it.
    pub id: String,
    pub title: String,
    pub body: String,
    pub icon: Option<Pixels>,
}

static ON: AtomicBool = AtomicBool::new(false);

/// `show` runs on the interface thread with each new one.
pub fn listen(on: bool, show: fn(Note)) {
    if ON.swap(on, Ordering::Relaxed) || !on {
        return;
    }
    super::spawn(move || {
        if let Err(e) = work(show) {
            crate::log(&format!("notificaciones: {e}"));
        }
        ON.store(false, Ordering::Relaxed);
    });
}

fn work(show: fn(Note)) -> Result<()> {
    let l = UserNotificationListener::Current()?;
    if l.RequestAccessAsync()?.join()? != UserNotificationListenerAccessStatus::Allowed {
        crate::log("notificaciones: Windows no da permiso");
        return Ok(());
    }
    let wic: IWICImagingFactory = unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)? };
    let mut seen: HashSet<u32> = l.GetNotificationsAsync(NotificationKinds::Toast)?.join()?.into_iter().filter_map(|n| n.Id().ok()).collect();
    // Windows only tells packaged programs about new ones: the others have to ask.
    while ON.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(1200));
        let Ok(list) = l.GetNotificationsAsync(NotificationKinds::Toast).and_then(|a| a.join()) else { continue };
        let mut now = HashSet::new();
        for n in list {
            let Ok(id) = n.Id() else { continue };
            now.insert(id);
            if !seen.contains(&id)
                && let Ok(note) = read(&n, &wic)
            {
                post(move || show(note));
            }
        }
        seen = now;
    }
    Ok(())
}

/// Those Windows keeps now, the newest first: its number, minutes since it came and what it says.
pub fn all(show: impl FnOnce(Vec<(u32, i64, Note)>) + Send + 'static) {
    super::spawn(move || {
        let get = || -> Result<Vec<(u32, i64, Note)>> {
            let l = UserNotificationListener::Current()?;
            if l.RequestAccessAsync()?.join()? != UserNotificationListenerAccessStatus::Allowed {
                return Ok(vec![]);
            }
            let wic: IWICImagingFactory = unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)? };
            let ago = |n: &UserNotification| Some(std::time::SystemTime::try_from(n.CreationTime().ok()?).ok()?.elapsed().unwrap_or_default().as_secs() as i64 / 60);
            let mut v: Vec<_> = l
                .GetNotificationsAsync(NotificationKinds::Toast)?
                .join()?
                .into_iter()
                .filter_map(|n| Some((n.Id().ok()?, ago(&n)?, read(&n, &wic).ok()?)))
                .collect();
            v.sort_by_key(|n| n.1);
            v.truncate(40);
            Ok(v)
        };
        let v = get().unwrap_or_else(|e| {
            crate::log(&format!("avisos: {e}"));
            vec![]
        });
        post(move || show(v));
    });
}

/// Takes them out of Windows' list too.
pub fn remove(numbers: Vec<u32>) {
    super::spawn(move || {
        if let Ok(l) = UserNotificationListener::Current() {
            numbers.into_iter().for_each(|n| drop(l.RemoveNotification(n)));
        }
    });
}

fn read(n: &UserNotification, wic: &IWICImagingFactory) -> Result<Note> {
    let info = n.AppInfo()?;
    let show = info.DisplayInfo()?;
    let mut texts = n.Notification()?.Visual()?.GetBinding(&KnownNotificationBindings::ToastGeneric()?)?.GetTextElements()?.into_iter().filter_map(|t| Some(t.Text().ok()?.to_string_lossy())).filter(|t| !t.trim().is_empty());
    let icon = || -> Result<Pixels> {
        let st = show.GetLogo(Size { Width: 64.0, Height: 64.0 })?.OpenReadAsync()?.join()?;
        let n = st.Size()?.min(4 << 20) as u32;
        let b = st.ReadAsync(&Buffer::Create(n)?, n, InputStreamOptions::None)?.join()?;
        let mut bytes = vec![0u8; b.Length()? as usize];
        DataReader::FromBuffer(&b)?.ReadBytes(&mut bytes)?;
        Pixels::decode(wic, &bytes, 128)
    };
    Ok(Note {
        app: show.DisplayName()?.to_string_lossy(),
        id: info.AppUserModelId()?.to_string_lossy(),
        title: texts.next().unwrap_or_default(),
        body: texts.collect::<Vec<_>>().join("\n"),
        icon: icon().ok(),
    })
}
