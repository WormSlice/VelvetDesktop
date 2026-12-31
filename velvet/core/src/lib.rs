//! Velvet Desktop's data: settings, mods, widgets, island, library and wallpaper layout. Same files and keys as the
//! C# versions (1.x), so an update keeps everything the user had.

pub mod adjust;
pub mod island;
pub mod layout;
pub mod library;
pub mod mods;
pub mod settings;
pub mod store;
pub mod widgets;

pub use store::{data_dir, load, save};

pub const NAME: &str = "Velvet Desktop";
pub const COMPANY: &str = "Quark Cloud Studios";
pub const REPO: &str = "WormSlice/VelvetDesktop";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Commands to the running program go through this pipe, one JSON object per line.
pub const PIPE: &str = r"\\.\pipe\VelvetDesktop";
