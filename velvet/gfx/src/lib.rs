//! Velvet Desktop's drawing engine: Direct3D 11 + Direct2D + DirectWrite, one GPU device per process.
//! Everything on screen (bar, menus, widgets, app window) goes through `Canvas`, so any of it can also be
//! rendered to a PNG without opening a window.

pub mod anim;
pub mod canvas;
pub mod controls;
pub mod glass;
pub mod gpu;
pub mod image;
pub mod path;
pub mod shader;
pub mod types;
pub mod ui;
pub mod video;
pub mod window;

pub use anim::{Ease, Spring};
pub use canvas::{Align, Canvas, Font, Paint, VAlign};
pub use glass::{Backdrop, Face, GlassPass, GlassStyle};
pub use gpu::Gpu;
pub use image::Image;
pub use shader::Shader;
pub use types::{Color, Rect, rect};
pub use ui::{Button, Event, Id, Response, Ui};
pub use windows;
pub use windows_core::Result;
