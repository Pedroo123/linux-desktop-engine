pub mod actions;
pub mod apps;
pub mod bundle;
pub mod color;
pub mod config;
pub mod error;
pub mod github;
pub mod paths;
pub mod pet;
pub mod platform;
pub mod render;
pub mod snapshot;
pub mod stats;
pub mod theme;
pub mod tuning;
#[cfg(feature = "gui")]
pub mod ui;

pub use error::{Error, Result};
