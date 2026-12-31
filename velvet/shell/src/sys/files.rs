//! Windows' own dialogs to choose files and folders.
use std::path::PathBuf;
use velvet_gfx::window::post;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::*;
use windows_core::{HSTRING, PCWSTR, Result};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    Pictures,
    Programs,
    /// Pictures, videos and packed wallpapers.
    Wallpapers,
    Folder,
}

/// Asks without holding the interface; `then` runs on its thread, only if the person chose something.
pub fn pick(what: What, several: bool, then: impl FnOnce(Vec<PathBuf>) + Send + 'static) {
    super::spawn(move || {
        if let Ok(v) = ask(what, several)
            && !v.is_empty()
        {
            post(move || then(v));
        }
    });
}

/// Sends a file or folder to the recycle bin.
pub fn to_bin(p: &std::path::Path) -> std::io::Result<()> {
    unsafe {
        let run = || -> Result<()> {
            let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_INPROC_SERVER)?;
            op.SetOperationFlags(FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI)?;
            let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(p.as_os_str()), None)?;
            op.DeleteItem(&item, None)?;
            op.PerformOperations()
        };
        run().map_err(|e| std::io::Error::other(e.message()))
    }
}

fn ask(what: What, several: bool) -> Result<Vec<PathBuf>> {
    let (name, list) = match what {
        What::Pictures => ("Imágenes", "*.jpg;*.jpeg;*.png;*.webp;*.bmp;*.gif;*.heic;*.avif"),
        What::Programs => ("Programas y accesos", "*.exe;*.lnk;*.url;*.bat;*.cmd"),
        What::Wallpapers => ("Fondos", "*.jpg;*.jpeg;*.png;*.webp;*.bmp;*.gif;*.heic;*.avif;*.mp4;*.mkv;*.webm;*.mov;*.avi;*.wmv;*.m4v;*.zip"),
        What::Folder => ("", ""),
    };
    unsafe {
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        let mut o = d.GetOptions()? | FOS_FORCEFILESYSTEM;
        if several {
            o |= FOS_ALLOWMULTISELECT;
        }
        if what == What::Folder {
            o |= FOS_PICKFOLDERS;
        }
        d.SetOptions(o)?;
        let (name, list, all) = (HSTRING::from(name), HSTRING::from(list), HSTRING::from("*.*"));
        let every = HSTRING::from("Todos los archivos");
        let types = [COMDLG_FILTERSPEC { pszName: PCWSTR(name.as_ptr()), pszSpec: PCWSTR(list.as_ptr()) }, COMDLG_FILTERSPEC { pszName: PCWSTR(every.as_ptr()), pszSpec: PCWSTR(all.as_ptr()) }];
        if what != What::Folder {
            d.SetFileTypes(&types)?;
        }
        d.Show(None)?;
        let v = d.GetResults()?;
        (0..v.GetCount()?)
            .map(|i| {
                let p = v.GetItemAt(i)?.GetDisplayName(SIGDN_FILESYSPATH)?;
                let s = p.to_string().unwrap_or_default();
                CoTaskMemFree(Some(p.0 as _));
                Ok(s.into())
            })
            .collect()
    }
}
