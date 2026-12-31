//! Used by the build scripts: compiles every .hlsl of a folder, so the program carries them ready and starts at once.
use std::path::Path;
use windows::Win32::Graphics::Direct3D::Fxc::*;
use windows::Win32::Graphics::Direct3D::ID3DBlob;
use windows_core::PCSTR;

fn compile(src: &str, target: &str) -> Result<Vec<u8>, String> {
    let target = std::ffi::CString::new(target).unwrap();
    let (mut code, mut errors) = (None, None);
    let bytes = |b: &ID3DBlob| unsafe { std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()).to_vec() };
    let r = unsafe {
        D3DCompile(
            src.as_ptr() as _,
            src.len(),
            PCSTR::null(),
            None,
            None,
            windows_core::s!("main"),
            PCSTR(target.as_ptr() as _),
            D3DCOMPILE_OPTIMIZATION_LEVEL3,
            0,
            &mut code,
            Some(&mut errors),
        )
    };
    match r {
        Ok(()) => Ok(bytes(code.as_ref().unwrap())),
        Err(e) => Err(errors.as_ref().map(|b| String::from_utf8_lossy(&bytes(b)).into_owned()).unwrap_or(e.to_string())),
    }
}

/// `name.hlsl` becomes `name.cso` in OUT_DIR. `common.hlsl`, if there is one, goes in front of the others, and
/// `*.vs.hlsl` are vertex shaders.
pub fn build(dir: &str) {
    println!("cargo:rerun-if-changed={dir}");
    let out = std::env::var("OUT_DIR").unwrap();
    let common = std::fs::read_to_string(Path::new(dir).join("common.hlsl")).unwrap_or_default();
    let files: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "hlsl")).collect();
    std::thread::scope(|s| {
        for p in &files {
            println!("cargo:rerun-if-changed={}", p.display());
            let name = p.file_stem().unwrap().to_string_lossy().into_owned();
            if name == "common" {
                continue;
            }
            let (common, out) = (&common, &out);
            s.spawn(move || {
                let vertex = name.ends_with(".vs");
                let src = std::fs::read_to_string(p).unwrap();
                let src = if vertex { src } else { format!("{common}\n#line 1\n{src}") };
                match compile(&src, if vertex { "vs_5_0" } else { "ps_5_0" }) {
                    Ok(code) => std::fs::write(Path::new(out).join(format!("{name}.cso")), code).unwrap(),
                    Err(e) => panic!("{}: {e}", p.display()),
                }
            });
        }
    });
}
