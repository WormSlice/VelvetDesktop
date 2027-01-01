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
                let src = format!("{common}\n#line 1\n{src}");
                match compile(&src, if vertex { "vs_5_0" } else { "ps_5_0" }) {
                    Ok(code) => std::fs::write(Path::new(out).join(format!("{name}.cso")), code).unwrap(),
                    Err(e) => panic!("{}: {e}", p.display()),
                }
            });
        }
    });
}

/// Gives the programs of this package their icon and their name in Windows (a `.res` written by hand: no SDK needed).
pub fn resources(ico: &str, about: &str) {
    println!("cargo:rerun-if-changed={ico}");
    let data = std::fs::read(ico).unwrap();
    let mut out = vec![];
    // Every .res starts with an empty entry.
    entry(&mut out, 0, 0, &[]);
    let n = u16::from_le_bytes([data[4], data[5]]);
    let mut group = data[..6].to_vec();
    for i in 0..n as usize {
        let e = &data[6 + i * 16..][..16];
        let at = |k: usize| u32::from_le_bytes(e[k..k + 4].try_into().unwrap()) as usize;
        entry(&mut out, 3, i as u16 + 1, &data[at(12)..][..at(8)]);
        group.extend_from_slice(&e[..12]);
        group.extend_from_slice(&(i as u16 + 1).to_le_bytes());
    }
    entry(&mut out, 14, 1, &group);
    entry(&mut out, 16, 1, &version(about, &std::env::var("CARGO_PKG_VERSION").unwrap()));
    let p = Path::new(&std::env::var("OUT_DIR").unwrap()).join("velvet.res");
    std::fs::write(&p, out).unwrap();
    println!("cargo:rustc-link-arg-bins={}", p.display());
}

fn entry(out: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(32u32.to_le_bytes());
    for v in [0xFFFF, kind, 0xFFFF, id] {
        out.extend(v.to_le_bytes());
    }
    out.extend([0; 16]);
    out.extend_from_slice(data);
    out.resize(out.len().next_multiple_of(4), 0);
}

/// VS_VERSIONINFO: a tree of blocks, each with its length, the length of its value, whether it is text, and its name.
fn version(about: &str, v: &str) -> Vec<u8> {
    fn block(name: &str, value: &[u8], text: bool, children: &[Vec<u8>]) -> Vec<u8> {
        let mut b = vec![0; 2];
        b.extend((if text { value.len() / 2 } else { value.len() } as u16).to_le_bytes());
        b.extend((text as u16).to_le_bytes());
        b.extend(wide(name));
        b.resize(b.len().next_multiple_of(4), 0);
        b.extend_from_slice(value);
        for c in children {
            b.resize(b.len().next_multiple_of(4), 0);
            b.extend_from_slice(c);
        }
        let n = b.len() as u16;
        b[..2].copy_from_slice(&n.to_le_bytes());
        b
    }
    fn wide(s: &str) -> Vec<u8> {
        s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
    }
    let p: Vec<u32> = v.split('.').map(|n| n.parse().unwrap_or(0)).chain([0; 4]).take(4).collect();
    let (hi, lo) = (p[0] << 16 | p[1], p[2] << 16 | p[3]);
    let fixed: Vec<u8> = [0xFEEF04BD, 0x10000, hi, lo, hi, lo, 0x3F, 0, 0x40004, 1, 0, 0, 0].iter().flat_map(|n: &u32| n.to_le_bytes()).collect();
    let texts = [("FileDescription", about), ("ProductName", "Velvet Desktop"), ("CompanyName", "Quark Cloud Studios"), ("LegalCopyright", "© 2026 Quark Cloud Studios. Todos los derechos reservados."), ("FileVersion", v), ("ProductVersion", v)];
    let table = block("040A04B0", &[], true, &texts.map(|(k, t)| block(k, &wide(t), true, &[])));
    let lang: Vec<u8> = [0x40Au16, 0x4B0].iter().flat_map(|n| n.to_le_bytes()).collect();
    block("VS_VERSION_INFO", &fixed, false, &[block("StringFileInfo", &[], true, &[table]), block("VarFileInfo", &[], true, &[block("Translation", &lang, false, &[])])])
}
