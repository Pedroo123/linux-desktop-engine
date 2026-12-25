//! Low-resolution pixel rendering. The UI scales these buffers up with a
//! nearest-neighbour filter.

pub mod canvas;
pub mod image;
pub mod particles;
pub mod scenes;
pub mod sprite;
pub mod wallpaper;

pub use canvas::Canvas;
