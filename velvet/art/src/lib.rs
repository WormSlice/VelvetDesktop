//! Everything drawn that is not interface: the animated wallpapers and the desktop widgets.
pub mod data;
pub mod scenes;
pub mod widgets;
pub use data::{Clock, Data, Music, Pc, Weather, epoch_day, month_days};
