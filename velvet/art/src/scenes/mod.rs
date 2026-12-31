//! The animated wallpapers: pixel shaders, plus a few painted with the canvas. `res` is the share of the screen's
//! resolution they are computed at and `fps` how often: soft pictures look the same at half of both.
use crate::Data;
use std::cell::RefCell;
use std::rc::Rc;
use velvet_gfx::windows::Win32::Graphics::Direct3D11::*;
use velvet_gfx::{Canvas, Color, Gpu, Image, Result, Shader};

pub mod painted;

#[derive(Clone, Copy)]
pub enum Body {
    Shader(&'static str),
    /// A picture painted once (first), then animated by the shader, which reads it as `tex`.
    Over(fn(&mut Canvas), &'static str),
    Painted(fn(&mut Canvas, &Data)),
}

pub struct Scene {
    pub id: &'static str,
    pub title: &'static str,
    pub body: Body,
    pub res: f32,
    pub fps: f32,
    /// Reacts to what is playing.
    pub music: bool,
}

const fn shader(id: &'static str, title: &'static str, src: &'static str, res: f32) -> Scene {
    Scene { id, title, body: Body::Shader(src), res, fps: 30.0, music: false }
}

macro_rules! hlsl {
    ($f:literal) => {
        concat!(include_str!("common.hlsl"), include_str!($f))
    };
}

pub const SCENES: &[Scene] = &[
    shader("aurora", "Aurora boreal", hlsl!("aurora.hlsl"), 0.6),
    shader("waves", "Olas al atardecer", hlsl!("waves.hlsl"), 0.75),
    Scene { body: Body::Over(painted::sakura, hlsl!("sakura.hlsl")), ..shader("sakura", "Sakura nocturno", "", 1.0) },
    shader("koi", "Estanque koi", hlsl!("koi.hlsl"), 0.6),
    shader("forest", "Bosque con niebla", hlsl!("forest.hlsl"), 0.75),
    shader("dunes", "Dunas al atardecer", hlsl!("dunes.hlsl"), 0.8),
    shader("summer", "Cielo de verano", hlsl!("summer.hlsl"), 0.75),
    shader("flow", "Gradiente fluido", hlsl!("flow.hlsl"), 0.4),
    shader("jelly", "Medusas", hlsl!("jelly.hlsl"), 0.75),
    shader("arcade", "Neón arcade", hlsl!("arcade.hlsl"), 0.8),
    shader("paper", "Valle de papel", hlsl!("paper.hlsl"), 0.8),
    shader("stars", "Constelación", hlsl!("stars.hlsl"), 0.75),
    shader("bubbles", "Burbujas de cristal", hlsl!("bubbles.hlsl"), 0.6),
    Scene { body: Body::Painted(painted::pixel), fps: 20.0, ..shader("pixel", "Aventura pixel", "", 1.0) },
    Scene { body: Body::Painted(painted::now_playing), music: true, ..shader("playing", "Ahora suena", "", 1.0) },
    Scene { body: Body::Painted(painted::vinyl), music: true, ..shader("vinyl", "Vinilo", "", 1.0) },
];

/// Folder names of the web versions in 1.x, so a chosen wallpaper keeps showing after the update.
pub fn from_old(folder: &str) -> Option<&'static Scene> {
    let id = match folder.strip_prefix("wallpaperly-")? {
        "bokeh" => "bubbles",
        "constellation" => "stars",
        "jellyfish" => "jelly",
        "koi-pond" => "koi",
        "misty-forest" => "forest",
        "neon-arcade" => "arcade",
        "now-playing" => "playing",
        "paper-valley" => "paper",
        "pixel-quest" => "pixel",
        "sakura-night" => "sakura",
        "summer-sky" => "summer",
        same => same,
    };
    find(id)
}

pub fn find(id: &str) -> Option<&'static Scene> {
    SCENES.iter().find(|s| s.id == id)
}

/// A scene ready to draw on one monitor.
pub struct Player {
    gpu: Rc<Gpu>,
    pub scene: &'static Scene,
    shader: Option<Shader>,
    /// The painted picture and the size it was painted for.
    still: RefCell<Option<(u32, u32, ID3D11ShaderResourceView)>>,
    canvas: RefCell<Canvas>,
}

impl Player {
    pub fn new(gpu: &Rc<Gpu>, scene: &'static Scene) -> Result<Player> {
        let shader = match scene.body {
            Body::Shader(s) | Body::Over(_, s) => Some(Shader::new(gpu, s, 20)?),
            Body::Painted(_) => None,
        };
        Ok(Player { gpu: gpu.clone(), scene, shader, still: Default::default(), canvas: RefCell::new(Canvas::new(gpu, 1.0)?) })
    }

    /// Size to draw at for a `w`×`h` monitor.
    pub fn size(&self, w: u32, h: u32) -> (u32, u32) {
        match self.scene.body {
            Body::Painted(_) if self.scene.id == "pixel" => (h * 180 / h.max(1) * w / h.max(1), 180),
            _ => ((w as f32 * self.scene.res) as u32, (h as f32 * self.scene.res) as u32),
        }
    }

    pub fn draw(&self, target: &ID3D11Texture2D, data: &Data, mouse: (f32, f32)) -> Result<()> {
        let (w, h) = Gpu::size(target);
        let mut input = None;
        match self.scene.body {
            Body::Painted(f) => {
                // Painted scenes are laid out on a 1080-tall page.
                let mut c = self.canvas.borrow_mut();
                let scale = if self.scene.id == "pixel" { 1.0 } else { h as f32 / 1080.0 };
                c.set_scale(scale);
                c.begin(target, Color::BLACK)?;
                f(&mut c, data);
                return c.end();
            }
            Body::Over(f, _) => {
                let mut still = self.still.borrow_mut();
                if still.as_ref().is_none_or(|s| (s.0, s.1) != (w, h)) {
                    let img = Canvas::offscreen(&self.gpu, w as f32 / (h as f32 / 1080.0), 1080.0, h as f32 / 1080.0, Color::CLEAR, f)?;
                    *still = Some((w, h, self.gpu.srv(&img.tex)?));
                }
                input = still.as_ref().map(|s| s.2.clone());
            }
            Body::Shader(_) => {}
        }
        let bass = data.bands.iter().take(6).sum::<f32>() / 6.0;
        let accent = data.music.accent.unwrap_or(Color::hex(0xE8634F));
        let (wf, hf) = (w as f32, h as f32);
        let k = [
            wf, hf, (data.time % 36000.0) as f32, wf / hf, mouse.0, mouse.1, bass, 0.0, accent.r, accent.g, accent.b, 1.0,
        ];
        self.shader.as_ref().unwrap().draw(&self.gpu.rtv(target)?, w, h, &k, &[input]);
        Ok(())
    }

    /// One frame as a picture.
    pub fn still(&self, w: u32, h: u32, data: &Data) -> Result<Image> {
        let (w, h) = self.size(w, h);
        let t = self.gpu.texture(w, h, false)?;
        self.draw(&t, data, (0.5, 0.5))?;
        Image::wrap(&self.gpu, t)
    }
}
