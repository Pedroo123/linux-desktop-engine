//! XDG locations. Everything is derived from one `Dirs` value so tests can
//! point the whole app at a temporary home.

use std::path::{Path, PathBuf};

pub const APP: &str = "linux-desktop-engine";

pub fn in_flatpak() -> bool {
    Path::new("/.flatpak-info").exists()
}

#[derive(Debug, Clone)]
pub struct Dirs {
    pub config: PathBuf,
    pub data: PathBuf,
    pub state: PathBuf,
    pub cache: PathBuf,
}

impl Dirs {
    pub fn from_env() -> Self {
        let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_else(|| ".".into()));
        let var = |name: &str, fallback: &str| {
            std::env::var_os(name)
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
                .unwrap_or_else(|| home.join(fallback))
        };
        let config = if in_flatpak() {
            var("HOST_XDG_CONFIG_HOME", ".config")
        } else {
            var("XDG_CONFIG_HOME", ".config")
        };
        Self {
            config,
            data: var("XDG_DATA_HOME", ".local/share"),
            state: var("XDG_STATE_HOME", ".local/state"),
            cache: var("XDG_CACHE_HOME", ".cache"),
        }
    }

    pub fn under(root: &Path) -> Self {
        Self {
            config: root.join("config"),
            data: root.join("data"),
            state: root.join("state"),
            cache: root.join("cache"),
        }
    }

    pub fn settings_file(&self) -> PathBuf {
        self.config.join(APP).join("config.toml")
    }

    pub fn user_themes(&self) -> PathBuf {
        self.data.join(APP).join("themes")
    }

    pub fn snapshot_dir(&self) -> PathBuf {
        self.state.join(APP).join("snapshot")
    }

    pub fn autostart_file(&self) -> PathBuf {
        self.config.join("autostart").join(format!("{APP}.desktop"))
    }
}
