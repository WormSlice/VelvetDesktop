use crate::{Gpu, Result};
use std::rc::Rc;
use windows::Win32::Graphics::Direct3D::Fxc::*;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows_core::PCSTR;

pub(crate) fn compile(src: &str, entry: &str, target: &str) -> Result<Vec<u8>> {
    let entry = std::ffi::CString::new(entry).unwrap();
    let target = std::ffi::CString::new(target).unwrap();
    let (mut code, mut errors) = (None, None);
    unsafe {
        let r = D3DCompile(
            src.as_ptr() as _,
            src.len(),
            PCSTR::null(),
            None,
            None,
            PCSTR(entry.as_ptr() as _),
            PCSTR(target.as_ptr() as _),
            D3DCOMPILE_OPTIMIZATION_LEVEL3,
            0,
            &mut code,
            Some(&mut errors),
        );
        let bytes = |b: &ID3DBlob| std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()).to_vec();
        if let Err(e) = r {
            let text = errors.as_ref().map(|b| String::from_utf8_lossy(&bytes(b)).into_owned()).unwrap_or_default();
            return Err(windows_core::Error::new(e.code(), format!("shader: {text}")));
        }
        Ok(bytes(code.as_ref().unwrap()))
    }
}

/// A full-target pixel shader. `main(float4 p:SV_Position, float2 uv:TEXCOORD0)`; constants in `cbuffer C:register(b0)`,
/// pictures in t0.. and one mirrored linear sampler in s0.
pub struct Shader {
    gpu: Rc<Gpu>,
    ps: ID3D11PixelShader,
    buf: ID3D11Buffer,
    len: usize,
}

impl Shader {
    pub fn new(gpu: &Rc<Gpu>, src: &str, constants: usize) -> Result<Shader> {
        let code = compile(src, "main", "ps_5_0")?;
        let len = constants.div_ceil(4) * 4;
        unsafe {
            let mut ps = None;
            gpu.device.CreatePixelShader(&code, None, Some(&mut ps))?;
            let desc = D3D11_BUFFER_DESC {
                ByteWidth: (len.max(4) * 4) as u32,
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                ..Default::default()
            };
            let mut buf = None;
            gpu.device.CreateBuffer(&desc, None, Some(&mut buf))?;
            Ok(Shader { gpu: gpu.clone(), ps: ps.unwrap(), buf: buf.unwrap(), len })
        }
    }

    /// Fills `target` (premultiplied output, no blending).
    pub fn draw(&self, target: &ID3D11RenderTargetView, w: u32, h: u32, constants: &[f32], inputs: &[Option<ID3D11ShaderResourceView>]) {
        let mut data = constants.to_vec();
        data.resize(self.len.max(4), 0.0);
        let c = &self.gpu.ctx;
        unsafe {
            c.UpdateSubresource(&self.buf, 0, None, data.as_ptr() as _, 0, 0);
            c.OMSetRenderTargets(Some(&[Some(target.clone())]), None);
            c.OMSetBlendState(None, None, u32::MAX);
            c.RSSetState(None);
            c.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: w as f32, Height: h as f32, MaxDepth: 1.0, ..Default::default() }]));
            c.IASetInputLayout(None);
            c.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            c.VSSetShader(&self.gpu.quad, None);
            c.PSSetShader(&self.ps, None);
            c.PSSetConstantBuffers(0, Some(&[Some(self.buf.clone())]));
            c.PSSetSamplers(0, Some(&[Some(self.gpu.sampler.clone())]));
            c.PSSetShaderResources(0, Some(inputs));
            c.Draw(3, 0);
            // Let go of the inputs and target so the next pass can use them the other way round.
            c.PSSetShaderResources(0, Some(&vec![None; inputs.len()]));
            c.OMSetRenderTargets(None, None);
        }
    }
}
