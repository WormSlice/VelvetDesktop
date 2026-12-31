//! A small HTTPS client over WinHTTP (Windows' own).
use windows::Win32::Networking::WinHttp::*;
use windows_core::{HSTRING, PCWSTR, Result, w};

struct Handle(*mut std::ffi::c_void);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}

fn own(h: *mut std::ffi::c_void) -> Result<Handle> {
    if h.is_null() { Err(windows_core::Error::from_thread()) } else { Ok(Handle(h)) }
}

/// Downloads `url` (https only), giving each piece to `sink` with the total size if known. Follows redirects.
pub fn fetch(url: &str, mut sink: impl FnMut(&[u8], Option<u64>) -> bool) -> Result<()> {
    let bad = |m: &str| windows_core::Error::new(windows::Win32::Foundation::E_FAIL, m);
    let rest = url.strip_prefix("https://").ok_or_else(|| bad("solo https"))?;
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    unsafe {
        let session = own(WinHttpOpen(w!("VelvetDesktop"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0))?;
        WinHttpSetTimeouts(session.0, 8000, 8000, 15000, 20000)?;
        let conn = own(WinHttpConnect(session.0, &HSTRING::from(host), INTERNET_DEFAULT_HTTPS_PORT, 0))?;
        let req = own(WinHttpOpenRequest(
            conn.0,
            w!("GET"),
            &HSTRING::from(format!("/{path}")),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        WinHttpSendRequest(req.0, None, None, 0, 0, 0)?;
        WinHttpReceiveResponse(req.0, std::ptr::null_mut())?;
        let number = |what: u32| -> Option<u32> {
            let (mut v, mut n) = (0u32, 4u32);
            WinHttpQueryHeaders(req.0, what | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(&mut v as *mut _ as _), &mut n, std::ptr::null_mut()).ok()?;
            Some(v)
        };
        let status = number(WINHTTP_QUERY_STATUS_CODE).unwrap_or(0);
        if status != 200 {
            return Err(bad(&format!("el servidor respondió {status}")));
        }
        let total = number(WINHTTP_QUERY_CONTENT_LENGTH).map(|n| n as u64);
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let mut n = 0;
            WinHttpReadData(req.0, buf.as_mut_ptr() as _, buf.len() as u32, &mut n)?;
            if n == 0 {
                return Ok(());
            }
            if !sink(&buf[..n as usize], total) {
                return Err(bad("cancelado"));
            }
        }
    }
}

/// The whole answer, up to 8 MB.
pub fn get(url: &str) -> Result<Vec<u8>> {
    let mut all = vec![];
    fetch(url, |p, _| {
        all.extend_from_slice(p);
        all.len() < 8 << 20
    })?;
    Ok(all)
}

pub fn json(url: &str) -> Option<serde_json::Value> {
    serde_json::from_slice(&get(url).ok()?).ok()
}

/// Escapes text for a query string.
pub fn escape(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
