//! Brightness of a laptop's own screen, through WMI.
use velvet_gfx::window::post;
use windows::Win32::System::Com::*;
use windows::Win32::System::Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::System::Wmi::*;
use windows_core::{BSTR, Result, w};

fn connect() -> Result<IWbemServices> {
    unsafe {
        let l: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
        let s = l.ConnectServer(&BSTR::from("ROOT\\WMI"), &BSTR::new(), &BSTR::new(), &BSTR::new(), 0, &BSTR::new(), None)?;
        CoSetProxyBlanket(&s, RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE, None, RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE, None, EOAC_NONE)?;
        Ok(s)
    }
}

fn first(s: &IWbemServices, query: &str) -> Result<IWbemClassObject> {
    unsafe {
        let e = s.ExecQuery(&BSTR::from("WQL"), &BSTR::from(query), WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY, None)?;
        let (mut row, mut n) = ([None], 0);
        e.Next(4000, &mut row, &mut n).ok()?;
        row[0].take().ok_or_else(windows_core::Error::empty)
    }
}

fn value(o: &IWbemClassObject, name: windows_core::PCWSTR) -> Result<VARIANT> {
    let mut v = VARIANT::default();
    unsafe { o.Get(name, 0, &mut v, None, None)? };
    Ok(v)
}

/// 0..1, or None if no screen of this PC allows it. Slow: only from a worker.
pub fn read() -> Option<f32> {
    let s = connect().ok()?;
    let o = first(&s, "SELECT CurrentBrightness FROM WmiMonitorBrightness WHERE Active=True").ok()?;
    let v = value(&o, w!("CurrentBrightness")).ok()?;
    i32::try_from(&v).ok().map(|n| n as f32 / 100.0)
}

/// Asks in a worker and gives the answer on the interface thread.
pub fn ask(f: impl FnOnce(Option<f32>) + Send + 'static) {
    super::spawn(move || {
        let b = read();
        post(move || f(b));
    });
}

static WANT: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);

/// Dragging sends many values: one worker applies the last.
pub fn set(v: f32) {
    use std::sync::atomic::Ordering::*;
    if WANT.swap((v.clamp(0.0, 1.0) * 100.0) as i32, AcqRel) >= 0 {
        return;
    }
    super::spawn(|| {
        let Ok(s) = connect() else {
            WANT.store(-1, Release);
            return;
        };
        loop {
            let v = WANT.load(Acquire);
            let _ = apply(&s, v as u8);
            if WANT.compare_exchange(v, -1, AcqRel, Relaxed).is_ok() {
                return;
            }
        }
    });
}

fn apply(s: &IWbemServices, percent: u8) -> Result<()> {
    unsafe {
        let o = first(s, "SELECT * FROM WmiMonitorBrightnessMethods WHERE Active=True")?;
        let path = value(&o, w!("__PATH"))?.to_string();
        let mut class = None;
        s.GetObject(&BSTR::from("WmiMonitorBrightnessMethods"), WBEM_FLAG_RETURN_WBEM_COMPLETE, None, Some(&mut class), None)?;
        let mut args = None;
        let class = class.ok_or_else(windows_core::Error::empty)?;
        class.GetMethod(w!("WmiSetBrightness"), 0, &mut args, std::ptr::null_mut())?;
        let a = args.ok_or_else(windows_core::Error::empty)?.SpawnInstance(0)?;
        a.Put(w!("Timeout"), 0, &VARIANT::from(0i32), 0)?;
        a.Put(w!("Brightness"), 0, &VARIANT::from(percent), 0)?;
        s.ExecMethod(&BSTR::from(path), &BSTR::from("WmiSetBrightness"), WBEM_FLAG_RETURN_WBEM_COMPLETE, None, &a, None, None)
    }
}
