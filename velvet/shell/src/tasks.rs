//! Open programs for the bar: which windows they have and which is in front. Heard from Windows' own notices.
use crate::apps::{self, App};
use crate::wins;
use crate::world::{self, Topic};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::time::Duration;
use velvet_gfx::window::post;
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Win {
    pub hwnd: isize,
    pub title: String,
    pub minimized: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Task {
    pub key: String,
    pub exe: String,
    pub aumid: String,
    pub name: String,
    /// For `apps::icon`.
    pub icon: String,
    pub windows: Vec<Win>,
    pub active: bool,
}

/// `dock_pins.json`, same as in 1.x.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "PascalCase")]
pub struct Pin {
    pub key: String,
    pub name: String,
    pub launch_path: String,
    pub aumid: Option<String>,
    pub target: Option<String>,
}

const PINS: &str = "dock_pins.json";

thread_local! {
    static TASKS: RefCell<Rc<Vec<Task>>> = Default::default();
    static PIN: RefCell<Vec<Pin>> = Default::default();
    static FULL: std::cell::Cell<Option<isize>> = const { std::cell::Cell::new(None) };
}

static DIRTY: AtomicBool = AtomicBool::new(true);
/// The last window of another program that had the focus (our menus take it for a moment).
static LAST_FRONT: AtomicIsize = AtomicIsize::new(0);

pub fn all() -> Rc<Vec<Task>> {
    TASKS.with(|t| t.borrow().clone())
}

/// Monitor where a program fills the whole screen.
pub fn fullscreen() -> Option<isize> {
    FULL.with(|f| f.get())
}

unsafe extern "system" fn heard(_: HWINEVENTHOOK, event: u32, h: HWND, object: i32, child: i32, _: u32, _: u32) {
    if object != OBJID_WINDOW.0 || child != 0 || h.is_invalid() {
        return;
    }
    unsafe {
        if event != EVENT_SYSTEM_FOREGROUND && GetAncestor(h, GA_ROOT) != h {
            return;
        }
        // Moving windows matter only when they fill or leave the screen.
        if event == EVENT_OBJECT_LOCATIONCHANGE && h != GetForegroundWindow() {
            return;
        }
    }
    if event == EVENT_SYSTEM_MINIMIZESTART {
        let h = h.0 as isize;
        velvet_gfx::window::post(move || crate::preview::keep(h));
    }
    DIRTY.store(true, Ordering::Relaxed);
}

pub fn start() {
    PIN.with(|p| *p.borrow_mut() = load_pins());
    std::thread::spawn(|| unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED);
        for (a, b) in [
            (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
            (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
            (EVENT_OBJECT_CREATE, EVENT_OBJECT_HIDE),
            (EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_NAMECHANGE),
            (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
        ] {
            let _ = SetWinEventHook(a, b, None, Some(heard), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
        }
        let mut first: HashMap<String, u32> = HashMap::new();
        let mut names: HashMap<String, (String, String)> = HashMap::new();
        let mut old = (vec![], None);
        let mut m = MSG::default();
        // Even without notices, a look every 5 seconds.
        let mut quiet = 0;
        loop {
            MsgWaitForMultipleObjectsEx(None, 1000, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&m);
            }
            quiet += 1;
            if !DIRTY.swap(false, Ordering::Relaxed) && quiet < 5 {
                continue;
            }
            quiet = 0;
            post(crate::under::changed);
            let new = (snapshot(&mut first, &mut names), wins::fullscreen());
            if new != old {
                old = new.clone();
                post(move || {
                    FULL.with(|f| f.set(new.1));
                    TASKS.with(|t| *t.borrow_mut() = Rc::new(new.0));
                    world::notify(Topic::Windows);
                });
            }
            // Bursts of notices count as one.
            std::thread::sleep(Duration::from_millis(60));
        }
    });
}

/// What Windows itself would put on its bar.
pub fn on_bar(h: HWND) -> bool {
    unsafe {
        if !IsWindowVisible(h).as_bool() || wins::is_cloaked(h) {
            return false;
        }
        let ex = GetWindowLongW(h, GWL_EXSTYLE) as u32;
        if ex & WS_EX_APPWINDOW.0 == 0
            && (ex & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) != 0 || GetWindow(h, GW_OWNER).is_ok_and(|o| !o.is_invalid()))
        {
            return false;
        }
        GetWindowTextLengthW(h) > 0
    }
}

fn snapshot(first: &mut HashMap<String, u32>, names: &mut HashMap<String, (String, String)>) -> Vec<Task> {
    let front = unsafe { GetForegroundWindow() };
    if wins::pid_of(front) != unsafe { GetCurrentProcessId() } {
        LAST_FRONT.store(front.0 as isize, Ordering::Relaxed);
    }
    let mut v: Vec<Task> = vec![];
    for h in wins::all().into_iter().filter(|h| on_bar(*h)) {
        let exe = wins::exe_of(h).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        let aumid = apps::aumid_of(h).unwrap_or_default();
        let key = if !aumid.is_empty() { aumid.clone() } else if !exe.is_empty() { exe.clone() } else { format!("pid:{}", wins::pid_of(h)) };
        let title = wins::title_of(h);
        let n = first.len() as u32;
        first.entry(key.clone()).or_insert(n);
        let i = v.iter().position(|t| t.key == key).unwrap_or_else(|| {
            let (name, icon) = names.get(&key).cloned().unwrap_or_else(|| {
                let d = describe(&aumid, &exe, &title, h);
                // While the list of programs is still being read, names are provisional.
                if !apps::INDEX.lock().unwrap().is_empty() {
                    names.insert(key.clone(), d.clone());
                }
                d
            });
            v.push(Task { key: key.clone(), exe, aumid, name, icon, ..Default::default() });
            v.len() - 1
        });
        v[i].active |= h == front;
        v[i].windows.push(Win { hwnd: h.0 as isize, title, minimized: unsafe { IsIconic(h).as_bool() } });
    }
    for t in &mut v {
        // The order they were opened in, not which is on top.
        t.windows.sort_by_key(|w| w.hwnd);
    }
    v.sort_by_key(|t| first.get(&t.key).copied().unwrap_or(u32::MAX));
    v
}

/// (name, icon)
fn describe(aumid: &str, exe: &str, title: &str, h: HWND) -> (String, String) {
    let index = apps::INDEX.lock().unwrap();
    let same = |a: &str, b: &str| !a.is_empty() && a.eq_ignore_ascii_case(b);
    let ends = |a: &&App| a.name.len() > 2 && [" - ", ": ", " — "].iter().any(|s| title.ends_with(&format!("{s}{}", a.name))) || a.name == title;
    let found = index
        .iter()
        .find(|a| same(&a.id, aumid))
        .or_else(|| index.iter().find(|a| same(&a.id, exe) || same(&a.target, exe)))
        .or_else(|| index.iter().filter(ends).max_by_key(|a| a.name.len()));
    if let Some(a) = found {
        return (a.name.clone(), a.path());
    }
    drop(index);
    if !exe.is_empty() {
        return (apps::file_name_of(Path::new(exe)), exe.into());
    }
    if !aumid.is_empty() {
        return (title.into(), format!("shell:AppsFolder\\{aumid}"));
    }
    (title.into(), format!("hwnd:{}", h.0 as usize))
}

// ---------- Pins ----------

pub(crate) fn load_pins() -> Vec<Pin> {
    if velvet_core::data_dir().join(PINS).exists() {
        return velvet_core::load(PINS);
    }
    // First time: the ones of Windows' own bar.
    let dir = std::env::var("APPDATA").unwrap_or_default() + "\\Microsoft\\Internet Explorer\\Quick Launch\\User Pinned\\TaskBar";
    let mut files: Vec<_> = std::fs::read_dir(dir).map(|d| d.flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "lnk")).collect()).unwrap_or_default();
    files.sort_by_key(|f: &std::path::PathBuf| f.metadata().and_then(|m| m.created()).ok());
    files
        .iter()
        .map(|f| {
            let name = f.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            let path = f.to_string_lossy().into_owned();
            let target = shortcut_target(f);
            Pin { key: target.clone().unwrap_or(path.clone()), name, launch_path: path, aumid: None, target }
        })
        .collect()
}

pub fn shortcut_target(lnk: &Path) -> Option<String> {
    use windows::Win32::System::Com::*;
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
    use windows_core::Interface;
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        l.cast::<IPersistFile>().ok()?.Load(&windows_core::HSTRING::from(lnk.as_os_str()), STGM_READ).ok()?;
        let mut b = [0u16; 1024];
        l.GetPath(&mut b, std::ptr::null_mut(), 0).ok()?;
        let s = String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)]);
        (!s.is_empty()).then_some(s)
    }
}

pub fn pins() -> Vec<Pin> {
    PIN.with(|p| p.borrow().clone())
}

pub fn set_pins(v: Vec<Pin>) {
    let _ = velvet_core::save(PINS, &v);
    PIN.with(|p| *p.borrow_mut() = v);
    world::notify(Topic::Windows);
}

fn is_explorer(p: &Pin) -> bool {
    p.target.as_deref().unwrap_or("").to_lowercase().ends_with("explorer.exe") || p.aumid.as_deref() == Some("Microsoft.Windows.Explorer") || p.name.contains("Explor")
}

pub fn matches(p: &Pin, t: &Task) -> bool {
    let same = |a: Option<&str>, b: &str| a.is_some_and(|a| !a.is_empty() && a.eq_ignore_ascii_case(b));
    same(p.aumid.as_deref(), &t.aumid)
        || same(p.target.as_deref(), &t.exe)
        || p.key.eq_ignore_ascii_case(&t.key)
        || (is_explorer(p) && t.exe.to_lowercase().ends_with("\\explorer.exe"))
}

pub fn pin_app(a: &App) {
    let mut v = pins();
    if !v.iter().any(|p| p.key.eq_ignore_ascii_case(&a.id)) {
        let target = (!a.target.is_empty()).then(|| a.target.clone());
        v.push(Pin { key: a.id.clone(), name: a.name.clone(), launch_path: a.path(), aumid: Some(a.id.clone()), target });
        set_pins(v);
    }
}

/// One place on the bar: a pinned program, an open one, or both.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub key: String,
    pub name: String,
    pub icon: String,
    pub launch: String,
    pub pinned: bool,
    pub active: bool,
    pub windows: Vec<Win>,
}

pub fn items() -> Vec<Item> {
    let tasks = all();
    let mut used = vec![false; tasks.len()];
    let mut out: Vec<Item> = pins()
        .into_iter()
        .map(|p| {
            let i = (0..tasks.len()).find(|i| !used[*i] && matches(&p, &tasks[*i]));
            let mut it = Item { key: format!("pin:{}", p.key), name: p.name.clone(), icon: p.launch_path.clone(), launch: p.launch_path.clone(), pinned: true, ..Default::default() };
            if let Some(i) = i {
                used[i] = true;
                (it.active, it.windows) = (tasks[i].active, tasks[i].windows.clone());
            }
            it
        })
        .collect();
    for (t, _) in tasks.iter().zip(&used).filter(|x| !x.1) {
        let launch = if t.aumid.is_empty() { t.exe.clone() } else { format!("shell:AppsFolder\\{}", t.aumid) };
        out.push(Item { key: format!("app:{}", t.key), name: t.name.clone(), icon: t.icon.clone(), launch, pinned: false, active: t.active, windows: t.windows.clone() });
    }
    out
}

pub fn toggle_pin(item: &Item) {
    let mut v = pins();
    if item.pinned {
        v.retain(|p| format!("pin:{}", p.key) != item.key);
    } else if let Some(t) = all().iter().find(|t| format!("app:{}", t.key) == item.key) {
        let some = |s: &String| (!s.is_empty()).then(|| s.clone());
        v.push(Pin { key: t.key.clone(), name: t.name.clone(), launch_path: item.launch.clone(), aumid: some(&t.aumid), target: some(&t.exe) });
    }
    set_pins(v);
}

// ---------- Windows ----------

/// Marks keys we press ourselves, so our own keyboard shortcuts ignore them.
pub const OWN: usize = 0x57504C59;

fn key(vk: VIRTUAL_KEY, up: bool) -> INPUT {
    let mut i = INPUT { r#type: INPUT_KEYBOARD, ..Default::default() };
    i.Anonymous.ki = KEYBDINPUT { wVk: vk, dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) }, dwExtraInfo: OWN, ..Default::default() };
    i
}

/// Presses a combination.
pub fn press(keys: &[VIRTUAL_KEY]) {
    let all: Vec<INPUT> = keys.iter().map(|k| key(*k, false)).chain(keys.iter().rev().map(|k| key(*k, true))).collect();
    unsafe { SendInput(&all, size_of::<INPUT>() as i32) };
}

/// Windows only lets a program change the front window right after some input: an unused key counts as one.
pub fn let_others_come_forward() {
    press(&[VIRTUAL_KEY(0xE8)]);
    unsafe {
        let _ = AllowSetForegroundWindow(ASFW_ANY);
    }
}

pub fn activate(h: isize) {
    let h = HWND(h as _);
    let_others_come_forward();
    unsafe {
        if IsIconic(h).as_bool() {
            let _ = ShowWindow(h, SW_RESTORE);
        }
        if !SetForegroundWindow(h).as_bool() || GetForegroundWindow() != h {
            SwitchToThisWindow(h, true);
        }
    }
}

pub fn minimize(h: isize) {
    crate::preview::keep(h);
    unsafe {
        let _ = ShowWindow(HWND(h as _), SW_MINIMIZE);
    }
}

pub fn close(h: isize) {
    unsafe {
        let _ = PostMessageW(Some(HWND(h as _)), WM_CLOSE, WPARAM(0), LPARAM(0));
    }
}

/// Forward if it was behind, down if it was in front. The bar never takes the focus, but its menus do.
pub fn activate_or_minimize(h: isize) {
    let front = unsafe { GetForegroundWindow() };
    let ours = wins::pid_of(front) == unsafe { GetCurrentProcessId() };
    let hidden = unsafe { IsIconic(HWND(h as _)).as_bool() };
    if front.0 as isize == h || (ours && LAST_FRONT.load(Ordering::Relaxed) == h && !hidden) { minimize(h) } else { activate(h) }
}

#[test]
fn a_pin_and_its_open_window_are_one_item() {
    let t = |key: &str, exe: &str| Task { key: key.into(), exe: exe.into(), name: key.into(), windows: vec![Win { hwnd: 1, title: "x".into(), minimized: false }], ..Default::default() };
    TASKS.with(|x| *x.borrow_mut() = Rc::new(vec![t("a", r"C:\a.exe"), t("w", r"C:\Windows\explorer.exe")]));
    let pin = |k: &str, target: &str| Pin { key: k.into(), name: k.into(), target: Some(target.into()), ..Default::default() };
    PIN.with(|p| *p.borrow_mut() = vec![pin("Explorador", r"C:\WINDOWS\Explorer.EXE"), pin("zzz", r"C:\z.exe")]);
    let i = items();
    assert_eq!(i.iter().map(|i| (i.key.as_str(), i.pinned, i.windows.len())).collect::<Vec<_>>(), [("pin:Explorador", true, 1), ("pin:zzz", true, 0), ("app:a", false, 1)]);
}
