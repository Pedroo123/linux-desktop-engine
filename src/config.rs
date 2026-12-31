use std::fs;

use serde::{Deserialize, Serialize};

use crate::{
    error::{Result, msg},
    paths::Dirs,
    theme::{PetKind, PetStyle},
};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Id of the applied theme; `None` until the user picks one.
    pub theme: Option<String>,
    /// GitHub username. The tray slot only exists when this is set.
    pub github: Option<String>,
    pub dock_visibility: DockVisibility,
    pub companion: Companion,
    /// Still wallpaper and software drawing, to save memory.
    pub low_memory: bool,
}

/// Which pet walks the dock, whatever the theme says.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Companion {
    /// The one the theme comes with.
    #[default]
    Theme,
    Dog,
    Cat,
    Bunny,
    Ghost,
    Bee,
    Hidden,
}

impl Companion {
    pub fn apply(self, pet: &mut PetStyle) {
        pet.kind = match self {
            Self::Theme => return,
            Self::Dog => PetKind::Dog,
            Self::Cat => PetKind::Cat,
            Self::Bunny => PetKind::Bunny,
            Self::Ghost => PetKind::Ghost,
            Self::Bee => PetKind::Bee,
            Self::Hidden => PetKind::None,
        };
    }
}

/// When the dock is on screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DockVisibility {
    /// Out of the way while the focused app is fullscreen.
    #[default]
    HideOnFullscreen,
    /// Hidden until the pointer touches its screen edge.
    AutoHide,
    AlwaysShow,
}

impl Settings {
    pub fn load(dirs: &Dirs) -> Result<Self> {
        match fs::read_to_string(dirs.settings_file()) {
            Ok(text) => toml::from_str(&text).map_err(msg),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error.into()),
        }
    }

    pub fn save(&self, dirs: &Dirs) -> Result<()> {
        let path = dirs.settings_file();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        // Write then rename so the running session never reads half a file.
        let temporary = path.with_extension("tmp");
        fs::write(&temporary, toml::to_string_pretty(self).map_err(msg)?)?;
        fs::rename(temporary, path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn older_settings_get_the_default_visibility() {
        let settings: Settings = toml::from_str("theme = \"summer\"").unwrap();
        assert_eq!(settings.dock_visibility, DockVisibility::HideOnFullscreen);
        let settings: Settings = toml::from_str("dock_visibility = \"auto-hide\"").unwrap();
        assert_eq!(settings.dock_visibility, DockVisibility::AutoHide);
    }
}
