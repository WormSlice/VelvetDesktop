//! Liquid glass over the wallpaper. Velvet draws the wallpaper itself, so the glass samples that same picture:
//! no screen capture and nothing to do while the picture behind stays still.
use crate::{Color, Gpu, Image, Rect, Result, Shader};
use std::cell::RefCell;
use std::rc::Rc;
use windows::Win32::Graphics::Direct3D11::*;

const BLUR: &str = r#"
cbuffer C:register(b0){float2 dir;float sigma;};
Texture2D t:register(t0);SamplerState s:register(s0);
float4 main(float4 p:SV_Position,float2 uv:TEXCOORD0):SV_Target{
  float3 c=0;float n=0;
  [loop] for(int i=-12;i<=12;i++){float w=exp(-i*i/(2*sigma*sigma));c+=t.SampleLevel(s,uv+dir*i,0).rgb*w;n+=w;}
  return float4(c/n,1);
}"#;

const GLASS: &str = r#"
cbuffer C:register(b0){float4 box;float2 screen;float radius;float blur;float4 tint;float bend;float bevel;float rim;float sat;float lift;float2 pad;};
Texture2D sharp:register(t0);Texture2D soft:register(t1);SamplerState s:register(s0);
float sd(float2 p,float2 b,float r){float2 q=abs(p)-b+r;return min(max(q.x,q.y),0)+length(max(q,0))-r;}
float3 look(float2 p){
  float2 uv=(box.xy+p)/screen;
  float3 a=sharp.SampleLevel(s,uv,0).rgb;
  return lerp(a,soft.SampleLevel(s,uv,0).rgb,smoothstep(0,.45,blur));
}
float4 main(float4 pos:SV_Position,float2 uv:TEXCOORD0):SV_Target{
  float2 p=uv*box.zw,c=box.zw*.5,q=p-c;
  float d=sd(q,c,radius);
  float2 n=float2(sd(q+float2(1,0),c,radius)-sd(q-float2(1,0),c,radius),sd(q+float2(0,1),c,radius)-sd(q-float2(0,1),c,radius));
  n/=max(length(n),1e-4);
  float t=saturate(1+d/bevel),k=1-sqrt(saturate(1-t*t));
  float2 off=-n*k*bend;
  float3 col=float3(look(p+off*1.06).r,look(p+off).g,look(p+off*.94).b);
  float l=dot(col,float3(.299,.587,.114));
  col=saturate(lerp(l.xxx,col,sat)+lift);
  col=lerp(col,tint.rgb,tint.a);
  float edge=saturate(1.6+d)*saturate(.8-d*1.2);
  float lit=pow(saturate(dot(n,normalize(float2(-.55,-.83)))),1.5)+.55*pow(saturate(dot(n,normalize(float2(.55,.83)))),2.);
  col+=rim*(edge*(.18+lit*.9)+k*lit*.10);
  float a=saturate(.5-d);
  return float4(saturate(col)*a,a);
}"#;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassStyle {
    /// 0 clear .. 1 fully frosted.
    pub blur: f32,
    pub tint: Color,
    /// How far the edge bends what is behind it, in logical pixels.
    pub bend: f32,
    pub bevel: f32,
    pub rim: f32,
    pub saturation: f32,
    pub lift: f32,
}

impl GlassStyle {
    pub const CLEAR: GlassStyle =
        GlassStyle { blur: 0.12, tint: Color::WHITE.a(0.07), bend: 26.0, bevel: 18.0, rim: 0.75, saturation: 1.25, lift: 0.02 };
    pub const FROST: GlassStyle =
        GlassStyle { blur: 1.0, tint: Color::hex(0x101014).a(0.38), bend: 14.0, bevel: 12.0, rim: 0.32, saturation: 1.5, lift: 0.0 };
    pub const LIGHT: GlassStyle =
        GlassStyle { blur: 1.0, tint: Color::hex(0xFFFFFF).a(0.62), bend: 14.0, bevel: 12.0, rim: 0.6, saturation: 1.5, lift: 0.0 };
}

pub struct GlassPass {
    blur: Shader,
    glass: Shader,
}

impl GlassPass {
    pub fn new(gpu: &Rc<Gpu>) -> Result<GlassPass> {
        Ok(GlassPass { blur: Shader::new(gpu, BLUR, 3)?, glass: Shader::new(gpu, GLASS, 20)? })
    }
}

/// What is behind the glass: the wallpaper of one monitor and a blurred copy at an eighth of its size.
pub struct Backdrop {
    gpu: Rc<Gpu>,
    pass: Rc<GlassPass>,
    sharp: ID3D11ShaderResourceView,
    soft: [(ID3D11Texture2D, ID3D11ShaderResourceView, ID3D11RenderTargetView); 2],
    size: (u32, u32),
    /// Goes up with every new frame, so cached glass knows it is out of date.
    pub version: std::cell::Cell<u64>,
}

impl Backdrop {
    pub fn new(gpu: &Rc<Gpu>, pass: &Rc<GlassPass>, tex: &ID3D11Texture2D) -> Result<Backdrop> {
        let size = Gpu::size(tex);
        let half = || -> Result<_> {
            let t = gpu.texture(size.0 / 8, size.1 / 8, false)?;
            let (s, r) = (gpu.srv(&t)?, gpu.rtv(&t)?);
            Ok((t, s, r))
        };
        let b = Backdrop {
            gpu: gpu.clone(),
            pass: pass.clone(),
            sharp: gpu.srv(tex)?,
            soft: [half()?, half()?],
            size,
            version: Default::default(),
        };
        b.refresh();
        Ok(b)
    }

    pub fn from_image(gpu: &Rc<Gpu>, pass: &Rc<GlassPass>, img: &Image) -> Result<Backdrop> {
        Self::new(gpu, pass, &img.tex)
    }

    /// The picture changed: blur it again.
    pub fn refresh(&self) {
        let (w, h) = (self.size.0 / 8, self.size.1 / 8);
        // The first pass starts wide enough to skip no pixels of the full picture.
        let steps = [([1.0, 0.0], 4.5), ([0.0, 1.0], 4.5), ([1.0, 0.0], 3.0), ([0.0, 1.0], 3.0)];
        for (i, (d, sigma)) in steps.iter().enumerate() {
            let src = if i == 0 { &self.sharp } else { &self.soft[(i + 1) % 2].1 };
            self.pass.blur.draw(&self.soft[i % 2].2, w, h, &[d[0] / w as f32, d[1] / h as f32, *sigma], &[Some(src.clone())]);
        }
        self.version.set(self.version.get() + 1);
    }

    /// Glass panel `r` (pixels, from this backdrop's corner) into a texture of the panel's size.
    pub fn render(&self, target: &ID3D11RenderTargetView, r: Rect, radius: f32, st: &GlassStyle, scale: f32) {
        let t = st.tint;
        let c = [
            r.x, r.y, r.w, r.h, self.size.0 as f32, self.size.1 as f32, radius, st.blur, t.r, t.g, t.b, t.a, st.bend * scale,
            (st.bevel * scale).min(r.w.min(r.h) / 2.0).max(1.0), st.rim, st.saturation, st.lift,
        ];
        let inputs = [Some(self.sharp.clone()), Some(self.soft[1].1.clone())];
        self.pass.glass.draw(target, r.w.ceil() as u32, r.h.ceil() as u32, &c, &inputs);
    }

    pub fn gpu(&self) -> &Rc<Gpu> {
        &self.gpu
    }
    pub fn size(&self) -> (u32, u32) {
        self.size
    }
}

pub(crate) struct Panel {
    pub key: [u32; 6],
    pub style: GlassStyle,
    pub version: u64,
    pub used: u64,
    pub target: ID3D11RenderTargetView,
    pub image: Image,
}

pub(crate) type Panels = RefCell<Vec<Panel>>;
