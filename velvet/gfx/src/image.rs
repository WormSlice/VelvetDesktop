use crate::{Gpu, Result};
use std::path::Path;
use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::Foundation::GENERIC_WRITE;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Imaging::*;
use windows_core::HSTRING;

/// A picture on the GPU. Cloning shares it.
#[derive(Clone)]
pub struct Image {
    pub tex: ID3D11Texture2D,
    pub bmp: ID2D1Bitmap1,
    pub w: f32,
    pub h: f32,
}

/// Decoded pixels (BGRA, premultiplied): what a worker thread hands over to become an `Image`.
#[derive(Clone)]
pub struct Pixels {
    pub w: u32,
    pub h: u32,
    pub data: Vec<u8>,
}

impl Pixels {
    pub fn load(wic: &IWICImagingFactory, path: &Path, max: u32) -> Result<Pixels> {
        unsafe {
            let dec = wic.CreateDecoderFromFilename(&HSTRING::from(path.as_os_str()), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?;
            Self::from_frame(wic, &dec.GetFrame(0)?.into(), max)
        }
    }

    pub fn decode(wic: &IWICImagingFactory, bytes: &[u8], max: u32) -> Result<Pixels> {
        unsafe {
            let s = wic.CreateStream()?;
            s.InitializeFromMemory(bytes)?;
            let dec = wic.CreateDecoderFromStream(&s, std::ptr::null(), WICDecodeMetadataCacheOnLoad)?;
            Self::from_frame(wic, &dec.GetFrame(0)?.into(), max)
        }
    }

    pub fn from_frame(wic: &IWICImagingFactory, src: &IWICBitmapSource, max: u32) -> Result<Pixels> {
        unsafe {
            let (mut w, mut h) = (0, 0);
            src.GetSize(&mut w, &mut h)?;
            let mut src = src.clone();
            if w.max(h) > max {
                let k = max as f64 / w.max(h) as f64;
                (w, h) = (((w as f64 * k) as u32).max(1), ((h as f64 * k) as u32).max(1));
                let sc = wic.CreateBitmapScaler()?;
                sc.Initialize(&src, w, h, WICBitmapInterpolationModeFant)?;
                src = sc.into();
            }
            let conv = wic.CreateFormatConverter()?;
            conv.Initialize(&src, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
            let mut data = vec![0u8; (w * h * 4) as usize];
            conv.CopyPixels(std::ptr::null(), w * 4, &mut data)?;
            Ok(Pixels { w, h, data })
        }
    }

    /// The colour that stands out: the family of tones with most vivid light, and its average. A mix of all would be mud.
    pub fn accent(&self) -> crate::Color {
        let mut tones = [[0f32; 4]; 18];
        for p in self.data.as_chunks::<4>().0.iter().step_by((self.data.len() / 4 / 6000).max(1)) {
            let c = crate::Color { r: p[2] as f32 / 255.0, g: p[1] as f32 / 255.0, b: p[0] as f32 / 255.0, a: 1.0 };
            let (h, s, v) = c.to_hsv();
            let k = 0.0005 + (s * v).powi(3);
            for (t, x) in tones[(h * 18.0) as usize % 18].iter_mut().zip([c.r * k, c.g * k, c.b * k, k]) {
                *t += x;
            }
        }
        let [r, g, b, n] = tones.into_iter().max_by(|a, b| a[3].total_cmp(&b[3])).unwrap();
        let n = n.max(1e-6);
        crate::Color { r: r / n, g: g / n, b: b / n, a: 1.0 }
    }
}

#[test]
fn accent_is_the_vivid_one() {
    // Mostly dark green, with some orange.
    let data = (0..400).flat_map(|i| if i % 10 == 0 { [20u8, 110, 240, 255] } else { [30, 50, 20, 255] }).collect();
    let (h, s, _) = Pixels { w: 20, h: 20, data }.accent().to_hsv();
    assert!((0.03..0.12).contains(&h) && s > 0.8);
}

impl Image {
    pub fn load(gpu: &Gpu, path: &Path, max: u32) -> Result<Image> {
        Self::from_pixels(gpu, &Pixels::load(&gpu.wic, path, max)?)
    }

    pub fn from_pixels(gpu: &Gpu, p: &Pixels) -> Result<Image> {
        let tex = gpu.texture(p.w, p.h, true)?;
        unsafe {
            gpu.ctx.UpdateSubresource(&tex, 0, None, p.data.as_ptr() as _, p.w * 4, 0);
            gpu.ctx.GenerateMips(&gpu.srv(&tex)?);
        }
        Self::from_mipped(gpu, tex)
    }

    fn from_mipped(gpu: &Gpu, tex: ID3D11Texture2D) -> Result<Image> {
        // Direct2D wants a single-level surface: it draws from a plain copy of the first level.
        let (w, h) = Gpu::size(&tex);
        let flat = gpu.texture(w, h, false)?;
        unsafe { gpu.ctx.CopySubresourceRegion(&flat, 0, 0, 0, 0, &tex, 0, None) };
        Self::wrap(gpu, flat)
    }

    /// Wraps a one-level texture without copying it.
    pub fn wrap(gpu: &Gpu, tex: ID3D11Texture2D) -> Result<Image> {
        let (w, h) = Gpu::size(&tex);
        unsafe {
            let dc = gpu.d2d.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            let bmp = gpu.bitmap(&dc, &tex, false, 96.0)?;
            Ok(Image { tex, bmp, w: w as f32, h: h as f32 })
        }
    }
}

/// Reads a texture back from the GPU.
pub fn read(gpu: &Gpu, tex: &ID3D11Texture2D) -> Result<Pixels> {
    unsafe {
        let mut d = D3D11_TEXTURE2D_DESC::default();
        tex.GetDesc(&mut d);
        d.Usage = D3D11_USAGE_STAGING;
        d.BindFlags = 0;
        d.MiscFlags = 0;
        d.MipLevels = 1;
        d.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        let mut st = None;
        gpu.device.CreateTexture2D(&d, None, Some(&mut st))?;
        let st = st.unwrap();
        gpu.ctx.CopySubresourceRegion(&st, 0, 0, 0, 0, tex, 0, None);
        let mut m = D3D11_MAPPED_SUBRESOURCE::default();
        gpu.ctx.Map(&st, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
        let row = d.Width as usize * 4;
        let mut data = Vec::with_capacity(row * d.Height as usize);
        for y in 0..d.Height as usize {
            data.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), row));
        }
        gpu.ctx.Unmap(&st, 0);
        Ok(Pixels { w: d.Width, h: d.Height, data })
    }
}

/// Saves as PNG or, when the name ends in .jpg, JPEG.
pub fn save(gpu: &Gpu, tex: &ID3D11Texture2D, path: &Path) -> Result<()> {
    let p = read(gpu, tex)?;
    save_pixels(&gpu.wic, &p, path)
}

pub fn save_pixels(wic: &IWICImagingFactory, p: &Pixels, path: &Path) -> Result<()> {
    unsafe {
        let jpg = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("jpg"));
        let s = wic.CreateStream()?;
        s.InitializeFromFilename(&HSTRING::from(path.as_os_str()), GENERIC_WRITE.0)?;
        let enc = wic.CreateEncoder(if jpg { &GUID_ContainerFormatJpeg } else { &GUID_ContainerFormatPng }, std::ptr::null())?;
        enc.Initialize(&s, WICBitmapEncoderNoCache)?;
        let mut f = None;
        enc.CreateNewFrame(&mut f, std::ptr::null_mut())?;
        let f = f.unwrap();
        f.Initialize(None)?;
        let bmp = wic.CreateBitmapFromMemory(p.w, p.h, &GUID_WICPixelFormat32bppPBGRA, p.w * 4, &p.data)?;
        let mut fmt = if jpg { GUID_WICPixelFormat24bppBGR } else { GUID_WICPixelFormat32bppBGRA };
        f.SetSize(p.w, p.h)?;
        f.SetPixelFormat(&mut fmt)?;
        let conv = wic.CreateFormatConverter()?;
        conv.Initialize(&bmp, &fmt, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        f.WriteSource(&conv, std::ptr::null())?;
        f.Commit()?;
        enc.Commit()
    }
}
