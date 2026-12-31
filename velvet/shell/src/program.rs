//! A program used as wallpaper (games, Unity, Godot, Rainmeter-like apps): its window is put behind the icons.
use crate::desk::Layer;
use crate::wins;
use std::cell::Cell;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command};
use std::rc::Rc;
use std::time::Instant;
use velvet_gfx::{Rect, Result, window};
use windows::Win32::Foundation::*;
use windows::Win32::System::JobObjects::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub struct Program {
    child: Child,
    /// Closes everything the program started when we let go of it, even after a crash of ours.
    job: HANDLE,
    timer: u64,
    window: Rc<Cell<HWND>>,
}

impl Program {
    pub fn start(exe: &Path, args: &str, area: Rect, layer: Option<Layer>) -> Result<Program> {
        let mut c = Command::new(exe);
        c.raw_arg(args);
        if let Some(d) = exe.parent() {
            c.current_dir(d);
        }
        let child = c.spawn().map_err(|e| windows_core::Error::new(E_FAIL, e.to_string()))?;
        let job = unsafe {
            let j = CreateJobObjectW(None, None)?;
            let mut i = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            i.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let _ = SetInformationJobObject(j, JobObjectExtendedLimitInformation, &i as *const _ as _, size_of_val(&i) as u32);
            let _ = AssignProcessToJobObject(j, HANDLE(child.as_raw_handle()));
            j
        };
        let window = Rc::new(Cell::new(HWND::default()));
        let (pid, slot, since) = (child.id(), window.clone(), Instant::now());
        // Its window takes a while to appear.
        let timer = window::timer(150, true, move || {
            if !slot.get().is_invalid() || since.elapsed().as_secs() > 30 {
                return;
            }
            let big = |h: &HWND| {
                let r = wins::frame(*h);
                r.w > 200.0 && r.h > 150.0
            };
            let found = wins::all().into_iter().find(|h| wins::pid_of(*h) == pid && unsafe { IsWindowVisible(*h).as_bool() } && big(h));
            if let (Some(h), Some(l)) = (found, layer) {
                slot.set(h);
                unsafe {
                    let st = GetWindowLongW(h, GWL_STYLE) as u32 & !(WS_CAPTION.0 | WS_THICKFRAME.0 | WS_SYSMENU.0 | WS_MAXIMIZEBOX.0 | WS_MINIMIZEBOX.0);
                    SetWindowLongW(h, GWL_STYLE, st as i32);
                    let ex = GetWindowLongW(h, GWL_EXSTYLE) as u32 & !WS_EX_APPWINDOW.0 | WS_EX_TOOLWINDOW.0;
                    SetWindowLongW(h, GWL_EXSTYLE, ex as i32);
                }
                l.attach(h, area);
            }
        });
        Ok(Program { child, job, timer, window })
    }

    /// shortcut: programs only disappear while paused, they are not frozen; freeze them if one turns out to be heavy.
    pub fn pause(&self, on: bool) {
        let h = self.window.get();
        if !h.is_invalid() {
            unsafe {
                let _ = ShowWindow(h, if on { SW_HIDE } else { SW_SHOWNOACTIVATE });
            }
        }
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        window::stop_timer(self.timer);
        unsafe {
            let _ = CloseHandle(self.job);
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
