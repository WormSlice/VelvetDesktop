use crate::Result;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct2D::{Common::{D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT}, *};
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows::Win32::System::Com::*;
use windows_core::Interface;

/// The process's GPU device. Everything that draws shares it.
pub struct Gpu {
    pub device: ID3D11Device,
    pub ctx: ID3D11DeviceContext,
    pub dxgi: IDXGIDevice,
    pub d2d: ID2D1Device,
    pub factory: ID2D1Factory1,
    pub dwrite: IDWriteFactory5,
    pub wic: IWICImagingFactory,
    pub sampler: ID3D11SamplerState,
    pub(crate) quad: ID3D11VertexShader,
    pub(crate) formats: RefCell<HashMap<u64, IDWriteTextFormat>>,
    pub(crate) fonts: RefCell<Option<IDWriteFontCollection1>>,
    pub(crate) own_families: RefCell<Vec<String>>,
}

impl Gpu {
    pub fn new() -> Result<Rc<Gpu>> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            // Before anything asks for the size of a screen.
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT;
            let mut made = None;
            // Default adapter (the one driving the screen, usually the low-power one); software only as a last resort.
            for (kind, flags) in [
                (D3D_DRIVER_TYPE_HARDWARE, flags),
                (D3D_DRIVER_TYPE_HARDWARE, D3D11_CREATE_DEVICE_BGRA_SUPPORT),
                (D3D_DRIVER_TYPE_WARP, D3D11_CREATE_DEVICE_BGRA_SUPPORT),
            ] {
                let (mut device, mut ctx) = (None, None);
                let r = D3D11CreateDevice(None, kind, HMODULE::default(), flags, None, D3D11_SDK_VERSION, Some(&mut device), None, Some(&mut ctx));
                match r {
                    Ok(()) => {
                        made = device.zip(ctx);
                        break;
                    }
                    Err(e) if kind == D3D_DRIVER_TYPE_WARP => return Err(e),
                    Err(_) => {}
                }
            }
            let (device, ctx) = made.expect("D3D11CreateDevice succeeded without a device");
            // The video decoder uses the device from its own threads.
            let _ = device.cast::<ID3D11Multithread>()?.SetMultithreadProtected(true);
            let dxgi: IDXGIDevice = device.cast()?;
            if let Ok(d1) = device.cast::<IDXGIDevice1>() {
                let _ = d1.SetMaximumFrameLatency(1);
            }
            let factory: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_MULTI_THREADED, None)?;
            let d2d = factory.CreateDevice(&dxgi)?;
            let dwrite: IDWriteFactory5 = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;

            let desc = D3D11_SAMPLER_DESC {
                Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
                AddressU: D3D11_TEXTURE_ADDRESS_MIRROR,
                AddressV: D3D11_TEXTURE_ADDRESS_MIRROR,
                AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
                MaxLOD: f32::MAX,
                ..Default::default()
            };
            let mut sampler = None;
            device.CreateSamplerState(&desc, Some(&mut sampler))?;
            let mut quad = None;
            device.CreateVertexShader(crate::shader!("quad.vs"), None, Some(&mut quad))?;

            Ok(Rc::new(Gpu {
                device,
                ctx,
                dxgi,
                d2d,
                factory,
                dwrite,
                wic,
                sampler: sampler.unwrap(),
                quad: quad.unwrap(),
                formats: Default::default(),
                fonts: Default::default(),
                own_families: Default::default(),
            }))
        }
    }

    /// Loads the app's own fonts from a folder; `Font` uses them by family name.
    pub fn load_fonts(&self, files: &[std::path::PathBuf]) -> Result<()> {
        unsafe {
            let b = self.dwrite.CreateFontSetBuilder()?;
            for f in files {
                let path = windows_core::HSTRING::from(f.as_os_str());
                if let Ok(file) = self.dwrite.CreateFontFileReference(&path, None) {
                    let _ = b.AddFontFile(&file);
                }
            }
            let c = self.dwrite.CreateFontCollectionFromFontSet(&b.CreateFontSet()?)?;
            let mut names = vec![];
            for i in 0..c.GetFontFamilyCount() {
                let s = c.GetFontFamily(i)?.GetFamilyNames()?;
                let mut buf = vec![0u16; s.GetStringLength(0)? as usize + 1];
                s.GetString(0, &mut buf)?;
                buf.pop();
                names.push(String::from_utf16_lossy(&buf));
            }
            *self.own_families.borrow_mut() = names;
            *self.fonts.borrow_mut() = Some(c);
            self.formats.borrow_mut().clear();
            Ok(())
        }
    }

    /// The vertex shader that covers the whole target with three vertices.
    pub fn quad(&self) -> &ID3D11VertexShader {
        &self.quad
    }

    pub fn own_families(&self) -> Vec<String> {
        self.own_families.borrow().clone()
    }

    pub fn texture(&self, w: u32, h: u32, mips: bool) -> Result<ID3D11Texture2D> {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: w.max(1),
            Height: h.max(1),
            MipLevels: if mips { 0 } else { 1 },
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
            CPUAccessFlags: 0,
            MiscFlags: if mips { D3D11_RESOURCE_MISC_GENERATE_MIPS.0 as u32 } else { 0 },
        };
        let mut t = None;
        unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut t))? };
        Ok(t.unwrap())
    }

    pub fn rtv(&self, t: &ID3D11Texture2D) -> Result<ID3D11RenderTargetView> {
        let desc = D3D11_RENDER_TARGET_VIEW_DESC {
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            ViewDimension: D3D11_RTV_DIMENSION_TEXTURE2D,
            ..Default::default()
        };
        let mut v = None;
        unsafe { self.device.CreateRenderTargetView(t, Some(&desc), Some(&mut v))? };
        Ok(v.unwrap())
    }

    pub fn srv(&self, t: &ID3D11Texture2D) -> Result<ID3D11ShaderResourceView> {
        let mut v = None;
        unsafe { self.device.CreateShaderResourceView(t, None, Some(&mut v))? };
        Ok(v.unwrap())
    }

    /// Wraps a texture so Direct2D can draw it (`target` = also draw into it).
    pub fn bitmap(&self, dc: &ID2D1DeviceContext, t: &ID3D11Texture2D, target: bool, dpi: f32) -> Result<ID2D1Bitmap1> {
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
            dpiX: dpi,
            dpiY: dpi,
            bitmapOptions: if target { D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW } else { D2D1_BITMAP_OPTIONS_NONE },
            colorContext: std::mem::ManuallyDrop::new(None),
        };
        unsafe { dc.CreateBitmapFromDxgiSurface(&t.cast::<IDXGISurface>()?, Some(&props)) }
    }

    pub fn size(t: &ID3D11Texture2D) -> (u32, u32) {
        let mut d = D3D11_TEXTURE2D_DESC::default();
        unsafe { t.GetDesc(&mut d) };
        (d.Width, d.Height)
    }
}
