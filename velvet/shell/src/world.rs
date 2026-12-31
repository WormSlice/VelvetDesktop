//! What the desktop knows about the outside: time, music, sound, the PC and the weather. Workers fill it in and the
//! drawings read a copy. Nothing is measured unless something on screen needs it.
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::time::Instant;
use velvet_art::{Clock, Data};
use windows::Win32::System::SystemInformation::GetLocalTime;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Topic {
    Music,
    Bands,
    Pc,
    Weather,
    Volume,
    /// Wi-Fi, Bluetooth, brightness, battery.
    Status,
    /// Open windows and the one in front.
    Windows,
    /// A wallpaper, mod or setting changed.
    Config,
}

struct World {
    data: RefCell<Data>,
    start: Instant,
    music_at: Cell<Instant>,
    needs: RefCell<HashSet<(Topic, String)>>,
    subs: RefCell<Vec<(u64, Topic, std::rc::Rc<dyn Fn()>)>>,
    next: Cell<u64>,
}

thread_local! {
    static WORLD: World = World {
        data: RefCell::new(Data { bands: vec![0.0; 64], ..Default::default() }),
        start: Instant::now(),
        music_at: Cell::new(Instant::now()),
        needs: Default::default(),
        subs: Default::default(),
        next: Cell::new(1),
    };
}

pub fn clock() -> Clock {
    let t = unsafe { GetLocalTime() };
    Clock {
        year: t.wYear as i32,
        month: t.wMonth as u32,
        day: t.wDay as u32,
        weekday: (t.wDayOfWeek as u32 + 6) % 7,
        hour: t.wHour as u32,
        minute: t.wMinute as u32,
        second: t.wSecond as u32,
        ms: t.wMilliseconds as u32,
    }
}

/// Seconds since the program started.
pub fn time() -> f64 {
    WORLD.with(|w| w.start.elapsed().as_secs_f64())
}

pub fn data() -> Data {
    WORLD.with(|w| {
        let mut d = w.data.borrow().clone();
        d.time = w.start.elapsed().as_secs_f64();
        d.now = clock();
        if d.music.playing {
            d.music.position += w.music_at.get().elapsed().as_secs_f64();
            if d.music.length > 0.0 {
                d.music.position = d.music.position.min(d.music.length);
            }
        }
        d
    })
}

/// Reads one thing without copying the rest.
pub fn read<R>(f: impl FnOnce(&Data) -> R) -> R {
    WORLD.with(|w| f(&w.data.borrow()))
}

/// Changes the data and tells who asked for that topic.
pub fn update(topic: Topic, f: impl FnOnce(&mut Data)) {
    WORLD.with(|w| {
        f(&mut w.data.borrow_mut());
        if topic == Topic::Music {
            w.music_at.set(Instant::now());
        }
    });
    notify(topic);
}

pub fn notify(topic: Topic) {
    let subs: Vec<_> = WORLD.with(|w| w.subs.borrow().iter().filter(|s| s.1 == topic).map(|s| s.2.clone()).collect());
    for s in subs {
        s();
    }
}

pub fn on(topic: Topic, f: impl Fn() + 'static) -> u64 {
    WORLD.with(|w| {
        let id = w.next.replace(w.next.get() + 1);
        w.subs.borrow_mut().push((id, topic, std::rc::Rc::new(f)));
        id
    })
}

pub fn off(id: u64) {
    WORLD.with(|w| w.subs.borrow_mut().retain(|s| s.0 != id));
}

/// `who` shows (or no longer shows) something about `topic`.
pub fn need(topic: Topic, who: &str, on: bool) {
    let changed = WORLD.with(|w| {
        let mut n = w.needs.borrow_mut();
        let had = n.iter().any(|x| x.0 == topic);
        if on {
            n.insert((topic, who.into()));
        } else {
            n.remove(&(topic, who.into()));
        }
        had != n.iter().any(|x| x.0 == topic)
    });
    if changed {
        crate::sys::needs_changed(topic);
    }
}

pub fn needed(topic: Topic) -> bool {
    WORLD.with(|w| w.needs.borrow().iter().any(|x| x.0 == topic))
}
