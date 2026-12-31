//! Processor, memory, disk, network and battery: once a second and only while something shows them.
use crate::world::{self, Topic};
use std::cell::{Cell, RefCell};
use std::time::Instant;
use velvet_gfx::window;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::{GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;
use windows_core::w;

thread_local! {
    static TIMER: Cell<Option<u64>> = const { Cell::new(None) };
    static CPU: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
    static NET: RefCell<Option<(Instant, u64, u64)>> = const { RefCell::new(None) };
}

/// Starts or stops the once-a-second reading.
pub fn sample() {
    let on = world::needed(Topic::Pc);
    TIMER.with(|t| match (on, t.get()) {
        (true, None) => {
            read();
            t.set(Some(window::timer(1000, true, read)));
        }
        (false, Some(id)) => {
            window::stop_timer(id);
            t.set(None);
            NET.with(|n| *n.borrow_mut() = None);
        }
        _ => {}
    });
}

fn read() {
    let (down, up) = network().unwrap_or_default();
    let cpu = cpu();
    let mem = memory();
    let (free, total) = disk();
    let (battery, charging) = battery();
    world::update(Topic::Pc, |d| {
        let p = &mut d.pc;
        p.cpu = cpu;
        p.cpu_log.push(cpu);
        let extra = p.cpu_log.len().saturating_sub(60);
        p.cpu_log.drain(..extra);
        (p.ram, p.ram_used_gb, p.ram_total_gb) = mem;
        p.disk = if total > 0.0 { 1.0 - free / total } else { 0.0 };
        p.disk_free_gb = free;
        (p.down_kbs, p.up_kbs) = (down, up);
        (p.battery, p.charging) = (battery, charging);
        p.uptime_min = unsafe { GetTickCount64() } / 60_000;
    });
}

fn cpu() -> f32 {
    let (mut idle, mut kernel, mut user) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
    unsafe {
        let _ = GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user));
    }
    let n = |f: FILETIME| (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64;
    let (i, t) = (n(idle), n(kernel) + n(user));
    let (i0, t0) = CPU.with(|c| c.replace((i, t)));
    if t0 == 0 || t <= t0 { 0.0 } else { (1.0 - (i - i0) as f32 / (t - t0) as f32).clamp(0.0, 1.0) }
}

/// (share used, GB used, GB in total)
fn memory() -> (f32, f32, f32) {
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    unsafe {
        let _ = GlobalMemoryStatusEx(&mut m);
    }
    let gb = |b: u64| b as f32 / (1u64 << 30) as f32;
    (m.dwMemoryLoad as f32 / 100.0, gb(m.ullTotalPhys - m.ullAvailPhys), gb(m.ullTotalPhys))
}

/// (free, total) of the system disk in GB.
fn disk() -> (f32, f32) {
    let (mut free, mut total) = (0u64, 0u64);
    unsafe {
        let _ = GetDiskFreeSpaceExW(w!("C:\\"), Some(&mut free), Some(&mut total), None);
    }
    (free as f32 / (1u64 << 30) as f32, total as f32 / (1u64 << 30) as f32)
}

pub fn battery() -> (Option<f32>, bool) {
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe {
        let _ = GetSystemPowerStatus(&mut s);
    }
    let has = s.BatteryFlag != 128 && s.BatteryFlag != 255 && s.BatteryLifePercent <= 100;
    (has.then_some(s.BatteryLifePercent as f32 / 100.0), s.ACLineStatus == 1)
}

/// The battery or the charger changed (Windows tells the tray's window).
pub fn power_changed() {
    let (b, c) = battery();
    if world::read(|d| (d.pc.battery, d.pc.charging)) != (b, c) {
        world::update(Topic::Status, |d| (d.pc.battery, d.pc.charging) = (b, c));
    }
}

pub fn on_battery() -> bool {
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s).is_ok() && s.ACLineStatus == 0 }
}

pub fn saver_on() -> bool {
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s).is_ok() && s.SystemStatusFlag == 1 }
}

/// KB/s down and up through the real network cards.
fn network() -> Option<(f32, f32)> {
    let (mut rx, mut tx) = (0u64, 0u64);
    unsafe {
        let mut t: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        GetIfTable2(&mut t).ok().ok()?;
        let rows = std::slice::from_raw_parts((*t).Table.as_ptr(), (*t).NumEntries as usize);
        for r in rows {
            // Bit 0: a physical card. Filters and virtual ones would count the same bytes again.
            if r.OperStatus == IfOperStatusUp && r.InterfaceAndOperStatusFlags._bitfield & 1 != 0 {
                rx += r.InOctets;
                tx += r.OutOctets;
            }
        }
        FreeMibTable(t as _);
    }
    let now = Instant::now();
    let old = NET.with(|n| n.borrow_mut().replace((now, rx, tx)))?;
    let dt = (now - old.0).as_secs_f32().max(0.2) * 1024.0;
    Some((rx.saturating_sub(old.1) as f32 / dt, tx.saturating_sub(old.2) as f32 / dt))
}
