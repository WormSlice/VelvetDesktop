use crate::{Gpu, Result};
use std::rc::Rc;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;

/// The compiled form of `name.hlsl` of this crate's shader folder (see `velvet-hlsl`).
#[macro_export]
macro_rules! shader {
    ($name:literal) => {
        include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".cso"))
    };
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
    pub fn new(gpu: &Rc<Gpu>, code: &[u8], constants: usize) -> Result<Shader> {
        let len = constants.div_ceil(4) * 4;
        unsafe {
            let mut ps = None;
            gpu.device.CreatePixelShader(code, None, Some(&mut ps))?;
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
