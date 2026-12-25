//! Everything that differs between desktops.

#[cfg(feature = "cosmic")]
pub mod cosmic;
pub mod gnome;
#[cfg(feature = "cosmic")]
pub mod toplevels;

use crate::{
    error::{Error, Result},
    paths::Dirs,
    snapshot::Snapshot,
    theme::Theme,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Desktop {
    Cosmic,
    Gnome,
    Other,
}

impl Desktop {
    pub fn from_name(current_desktop: &str) -> Self {
        let name = current_desktop.to_ascii_uppercase();
        if name.split(':').any(|part| part == "COSMIC") {
            Self::Cosmic
        } else if name.split(':').any(|part| part == "GNOME") {
            Self::Gnome
        } else {
            Self::Other
        }
    }

    pub fn detect() -> Self {
        Self::from_name(&std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default())
    }
}

pub trait Platform {
    /// Restyles the desktop, recording the original state in `snapshot`
    /// before touching anything.
    fn apply(&self, theme: &Theme, snapshot: &Snapshot) -> Result<()>;

    fn restore(&self, snapshot: &Snapshot) -> Result<()> {
        snapshot.restore()
    }

    /// Desktop entry ids pinned to the system dock.
    fn favorites(&self) -> Vec<String>;
}

pub fn current(dirs: &Dirs) -> Result<Box<dyn Platform>> {
    match Desktop::detect() {
        #[cfg(feature = "cosmic")]
        Desktop::Cosmic => Ok(Box::new(cosmic::Cosmic::new(dirs))),
        Desktop::Gnome => Ok(Box::new(gnome::Gnome::new(dirs))),
        _ => Err(Error::Message(
            "this desktop is not supported yet (COSMIC and GNOME are)".into(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_desktops() {
        assert_eq!(Desktop::from_name("COSMIC"), Desktop::Cosmic);
        assert_eq!(Desktop::from_name("ubuntu:GNOME"), Desktop::Gnome);
        assert_eq!(Desktop::from_name("X-Cinnamon"), Desktop::Other);
    }
}
