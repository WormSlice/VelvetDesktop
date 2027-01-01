//! What Windows itself offers on the desktop: how its icons are laid out, asked of Explorer's own view, and the commands of
//! its menu, with those other programs add. All of it lives in a worker that ends with the menu that shows it.
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{GUID, Interface, PCSTR, PSTR, PWSTR, Result};

#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    /// A command of Windows' menu.
    Run(u32),
    Size(i32),
    Arrange(bool),
    Grid(bool),
    /// Number of the property of the files.
    Sort(u32),
    Refresh,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    Item { text: String, verb: String, on: bool, run: Do },
    Group(String, Vec<Node>),
    Line,
}

/// Name, size, kind and date of a file.
pub const SORTS: [(&str, u32); 4] = [("Nombre", 10), ("Tamaño", 12), ("Tipo", 4), ("Fecha", 14)];
pub const SIZES: [(&str, i32); 3] = [("Iconos grandes", 96), ("Iconos medianos", 48), ("Iconos pequeños", 32)];
const FILE: GUID = GUID::from_u128(0xB725F130_47EF_101A_A5F1_02608C9EEBAC);
const FIRST: u32 = 1;
const LAST: u32 = 0x7FFF;

/// Explorer's view of the desktop.
fn view() -> Result<IShellView> {
    unsafe {
        let all: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL)?;
        let mut h = 0;
        let d = all.FindWindowSW(&VARIANT::from(CSIDL_DESKTOP as i32), &VARIANT::default(), SWC_DESKTOP, &mut h, SWFO_NEEDDISPATCH)?;
        let b: IShellBrowser = d.cast::<IServiceProvider>()?.QueryService(&SID_STopLevelBrowser)?;
        b.QueryActiveShellView()
    }
}

/// How the icons are now and what can be done with them.
fn layout(v: &IShellView) -> Result<Vec<Node>> {
    let v: IFolderView2 = v.cast()?;
    let item = |text: &str, on: bool, run: Do| Node::Item { text: text.into(), verb: String::new(), on, run };
    unsafe {
        let (mut mode, mut size) = (FOLDERVIEWMODE::default(), 0);
        v.GetViewModeAndIconSize(&mut mode, &mut size)?;
        let flags = v.GetCurrentFolderFlags()? as i32;
        let (auto, grid) = (flags & FWF_AUTOARRANGE.0 != 0, flags & FWF_SNAPTOGRID.0 != 0);
        let mut by = [SORTCOLUMN::default()];
        let by = v.GetSortColumns(&mut by).map(|_| by[0].propkey).unwrap_or_default();
        let mut look: Vec<Node> = SIZES.iter().map(|(t, n)| item(t, size == *n, Do::Size(*n))).collect();
        look.extend([Node::Line, item("Organizar solos", auto, Do::Arrange(!auto)), item("Alinear a la cuadrícula", grid, Do::Grid(!grid))]);
        let sort = SORTS.iter().map(|(t, n)| item(t, by.fmtid == FILE && by.pid == *n, Do::Sort(*n))).collect();
        Ok(vec![Node::Group("Ver".into(), look), Node::Group("Ordenar por".into(), sort), item("Actualizar", false, Do::Refresh)])
    }
}

fn arrange(v: &IShellView, d: &Do) -> Result<()> {
    unsafe {
        if *d == Do::Refresh {
            return v.Refresh();
        }
        let v: IFolderView2 = v.cast()?;
        let flag = |f: FOLDERFLAGS, on: bool| v.SetCurrentFolderFlags(f.0 as u32, if on { f.0 as u32 } else { 0 });
        match d {
            Do::Size(n) => v.SetViewModeAndIconSize(FVM_ICON, *n),
            Do::Arrange(on) => flag(FWF_AUTOARRANGE, *on),
            Do::Grid(on) => flag(FWF_SNAPTOGRID, *on),
            Do::Sort(n) => v.SetSortColumns(&[SORTCOLUMN { propkey: PROPERTYKEY { fmtid: FILE, pid: *n }, direction: if *n == 12 || *n == 14 { SORT_DESCENDING } else { SORT_ASCENDING } }]),
            _ => Ok(()),
        }
    }
}

/// The commands for an empty place of the desktop.
struct Commands {
    menu: HMENU,
    c: IContextMenu,
}

impl Drop for Commands {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyMenu(self.menu);
        }
    }
}

impl Commands {
    fn new() -> Result<Commands> {
        unsafe {
            let c: IContextMenu = SHGetDesktopFolder()?.CreateViewObject(HWND::default())?;
            let m = Commands { menu: CreatePopupMenu()?, c };
            m.c.QueryContextMenu(m.menu, 0, FIRST, LAST, CMF_NORMAL | CMF_NODEFAULT).ok()?;
            Ok(m)
        }
    }

    fn verb(&self, id: u32) -> String {
        let mut b = [0u16; 128];
        unsafe {
            let _ = self.c.GetCommandString((id - FIRST) as usize, GCS_VERBW, None, PSTR(b.as_mut_ptr() as _), 128);
        }
        String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)])
    }

    fn list(&self, menu: HMENU, deep: u32) -> Vec<Node> {
        let mut out = vec![];
        let count = unsafe { GetMenuItemCount(Some(menu)) };
        for i in 0..count.max(0) as u32 {
            let mut b = [0u16; 260];
            let mut e = MENUITEMINFOW { cbSize: size_of::<MENUITEMINFOW>() as u32, fMask: MIIM_FTYPE | MIIM_STATE | MIIM_ID | MIIM_SUBMENU | MIIM_STRING, dwTypeData: PWSTR(b.as_mut_ptr()), cch: 259, ..Default::default() };
            if unsafe { GetMenuItemInfoW(menu, i, true, &mut e) }.is_err() {
                continue;
            }
            if e.fType.contains(MFT_SEPARATOR) {
                out.push(Node::Line);
                continue;
            }
            let text = String::from_utf16_lossy(&b[..e.cch as usize]);
            let text = tidy(&text);
            if text.is_empty() || e.fState.0 & MFS_DISABLED.0 != 0 {
                continue;
            }
            if !e.hSubMenu.is_invalid() {
                // Some are only filled when they are about to be seen.
                if deep < 2 && let Ok(c) = self.c.cast::<IContextMenu2>() {
                    let _ = unsafe { c.HandleMenuMsg(WM_INITMENUPOPUP, WPARAM(e.hSubMenu.0 as usize), LPARAM(i as isize)) };
                }
                let list = if deep < 2 { self.list(e.hSubMenu, deep + 1) } else { vec![] };
                if !list.is_empty() {
                    out.push(Node::Group(text, list));
                }
            } else if (FIRST..=LAST).contains(&e.wID) {
                out.push(Node::Item { text, verb: self.verb(e.wID), on: e.fState.0 & MFS_CHECKED.0 != 0, run: Do::Run(e.wID) });
            }
        }
        neat(out)
    }

    fn run(&self, id: u32) -> Result<()> {
        let i = CMINVOKECOMMANDINFO { cbSize: size_of::<CMINVOKECOMMANDINFO>() as u32, lpVerb: PCSTR((id - FIRST) as usize as _), nShow: SW_SHOWNORMAL.0, ..Default::default() };
        unsafe { self.c.InvokeCommand(&i) }
    }
}

/// Without the letter of its key nor the shortcut.
fn tidy(s: &str) -> String {
    let s = s.split('\t').next().unwrap_or("");
    s.replace("&&", "\u{1}").replace('&', "").replace('\u{1}', "&").trim().to_string()
}

/// No lines at the ends, nor two together.
pub fn neat(list: Vec<Node>) -> Vec<Node> {
    let mut out: Vec<Node> = vec![];
    for n in list {
        if n != Node::Line || out.last().is_some_and(|l| *l != Node::Line) {
            out.push(n);
        }
    }
    if out.last() == Some(&Node::Line) {
        out.pop();
    }
    out
}

/// Asks for the list, which goes to `tell` from the worker, and waits for what to do until the other end goes away.
pub fn open(tell: impl FnOnce(Vec<Node>) + Send + 'static) -> Sender<Do> {
    let (tx, rx) = channel();
    std::thread::spawn(move || unsafe {
        if CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE).is_ok() {
            serve(tell, rx);
            CoUninitialize();
        }
    });
    tx
}

fn serve(tell: impl FnOnce(Vec<Node>), rx: Receiver<Do>) {
    let note = |what: &str, e: windows_core::Error| crate::log(&format!("menú de Windows, {what}: {e}"));
    let v = view().map_err(|e| note("iconos", e)).ok();
    let c = Commands::new().map_err(|e| note("opciones", e)).ok();
    let mut list = v.as_ref().and_then(|v| layout(v).map_err(|e| note("vista", e)).ok()).unwrap_or_default();
    if let Some(c) = &c {
        list.push(Node::Line);
        list.extend(c.list(c.menu, 0));
    }
    tell(neat(list));
    loop {
        match rx.recv_timeout(Duration::from_millis(30)) {
            Ok(d) => {
                let r = match (&d, &c, &v) {
                    (Do::Run(id), Some(c), _) => c.run(*id),
                    (_, _, Some(v)) => arrange(v, &d),
                    _ => Ok(()),
                };
                if let Err(e) = r {
                    note(&format!("{d:?}"), e);
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        // Other programs' parts live in this thread and need its messages.
        let mut m = MSG::default();
        unsafe {
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&m);
            }
        }
    }
}

#[test]
fn names_come_without_their_keys() {
    assert_eq!((tidy("&Pegar\tCtrl+V").as_str(), tidy("Ver && or&denar").as_str()), ("Pegar", "Ver & ordenar"));
    let line = || Node::Line;
    let item = || Node::Group("a".into(), vec![]);
    assert_eq!(neat(vec![line(), item(), line(), line(), item(), line()]), vec![item(), line(), item()]);
}
