use std::fs;

use serde::{Deserialize, Serialize};

use crate::{
    error::{Result, msg},
    paths::Dirs,
};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Id of the applied theme; `None` until the user picks one.
    pub theme: Option<String>,
    /// GitHub username. The tray slot only exists when this is set.
    pub github: Option<String>,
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
