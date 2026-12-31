#![windows_subsystem = "windows"]
use velvet_app::{App, kit, start_desktop};
use velvet_gfx::{Gpu, rect, window};
use velvet_shell::{apps, log, monitors, set_gpu, world};
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{HSTRING, w};

const TITLE: windows_core::PCWSTR = w!("Velvet Desktop ");

/// velvet-app.exe [page | --quit]
fn main() {
    let page = std::env::args().nth(1).unwrap_or_default();
    // One window: the second copy brings the first one forward and tells it where to go.
    let mine = std::env::var("VELVET_DATA").map(velvet_gfx::ui::id).unwrap_or(0);
    let first = unsafe { CreateMutexW(None, true, &HSTRING::from(format!("VelvetApp{mine:x}"))).is_ok() && GetLastError() != ERROR_ALREADY_EXISTS };
    if first && page == "--quit" {
        return;
    }
    if !first {
        unsafe {
            if let Ok(h) = FindWindowW(w!("VelvetWindow"), TITLE) {
                let _ = std::fs::write(note(), &page);
                let _ = PostMessageW(Some(h), WM_APP + 9, WPARAM(0), LPARAM(0));
                if page == "--quit" {
                    for _ in 0..60 {
                        if !IsWindow(Some(h)).as_bool() {
                            break;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(100));
                    }
                    return;
                }
                if IsIconic(h).as_bool() {
                    let _ = ShowWindow(h, SW_RESTORE);
                }
                let _ = SetForegroundWindow(h);
            }
        }
        return;
    }
    std::panic::set_hook(Box::new(|i| log(&format!("app, fallo: {i}"))));
    if let Err(e) = run(&page) {
        log(&format!("la app no arranca: {e}"));
    }
}

fn note() -> std::path::PathBuf {
    std::env::temp_dir().join("velvet-app-page.txt")
}

fn run(page: &str) -> velvet_gfx::Result<()> {
    let gpu = Gpu::new()?;
    set_gpu(&gpu);
    apps::start();
    // Icons and pictures arrive from workers.
    world::on(world::Topic::Windows, || {
        velvet_app::preview::icons_arrived();
        kit::redraw();
    });
    let mut app = App::new();
    app.go(page);
    app.store.refresh();
    let v = monitors::all();
    let m = v.first().cloned().ok_or_else(|| windows_core::Error::new(E_FAIL, "no hay pantalla"))?;
    let (w, h) = ((1220.0 * m.scale).min(m.work.w * 0.94), (800.0 * m.scale).min(m.work.h * 0.94));
    let r = rect(m.work.cx() - w / 2.0, m.work.cy() - h / 2.0, w, h);
    let win = window::Window::new(&gpu, "Velvet Desktop ", window::Kind::App, r, Box::new(Host(app)))?;
    win.min_size.set((960.0, 620.0));
    win.accept_files();
    kit::set_window(&win);
    win.show(true);
    kit::ask(serde_json::json!({ "do": "state" }), |a| {
        if a.is_none() {
            start_desktop();
            window::timer(2500, false, || kit::later(|app| app.store.refresh()));
        }
    });
    window::timer(4000, false, || kit::later(|app| velvet_app::settings::look_for_news(app, true)));
    window::run();
    window::exit()
}

/// The app plus the note a second copy leaves.
struct Host(App);

impl window::View for Host {
    fn paint(&mut self, ui: &mut velvet_gfx::Ui, win: &window::Window) {
        self.0.paint(ui, win);
    }
    fn message(&mut self, win: &window::Window, msg: u32, w: WPARAM, l: LPARAM) -> Option<isize> {
        if msg == WM_APP + 9 {
            let page = std::fs::read_to_string(note()).unwrap_or_default();
            if page == "--quit" {
                let h = win.hwnd.0 as isize;
                window::timer(0, false, move || unsafe {
                    let _ = PostMessageW(Some(HWND(h as _)), WM_CLOSE, WPARAM(0), LPARAM(0));
                });
            } else if !page.is_empty() {
                self.0.go(&page);
            }
            win.redraw();
            return Some(0);
        }
        self.0.message(win, msg, w, l)
    }
    fn close(&mut self, win: &window::Window) -> bool {
        self.0.close(win)
    }
}
