//! COSMIC: colors go through its own theme library, and its dock is turned
//! off by removing it from the panel list.

use std::path::PathBuf;

use cosmic_config::{Config, ConfigGet, ConfigSet, CosmicConfigEntry};
use cosmic_theme::{Theme as CosmicColors, ThemeBuilder, ThemeMode};
use palette::{Srgb, Srgba};

use super::Platform;
use crate::{
    color::Rgba,
    error::{Result, msg},
    paths::Dirs,
    snapshot::{Snapshot, Target},
    theme::Theme,
};

const PANEL: &str = "com.system76.CosmicPanel";
const APP_LIST: &str = "com.system76.CosmicAppList";
const MODE: &str = "com.system76.CosmicTheme.Mode";

pub struct Cosmic {
    config_home: PathBuf,
    /// Use `config_home` as given, without system-wide defaults.
    isolated: bool,
}

impl Cosmic {
    pub fn new(dirs: &Dirs) -> Self {
        // Under Flatpak cosmic-config would pick the sandbox's folder, so the
        // host path is passed explicitly.
        Self { config_home: dirs.config.clone(), isolated: crate::paths::in_flatpak() }
    }

    pub fn isolated(dirs: &Dirs) -> Self {
        Self { config_home: dirs.config.clone(), isolated: true }
    }

    fn config(&self, name: &str, version: u64) -> Result<Config> {
        if self.isolated {
            Config::with_custom_path(name, version, self.config_home.clone()).map_err(msg)
        } else {
            Config::new(name, version).map_err(msg)
        }
    }

    fn folder(&self, name: &str, version: u64) -> PathBuf {
        self.config_home.join("cosmic").join(name).join(format!("v{version}"))
    }

    fn targets(&self) -> Vec<Target> {
        let mut targets: Vec<Target> = [
            (cosmic_theme::DARK_THEME_ID, CosmicColors::VERSION),
            (cosmic_theme::LIGHT_THEME_ID, CosmicColors::VERSION),
            (cosmic_theme::DARK_THEME_BUILDER_ID, ThemeBuilder::VERSION),
            (cosmic_theme::LIGHT_THEME_BUILDER_ID, ThemeBuilder::VERSION),
            (MODE, ThemeMode::VERSION),
        ]
        .into_iter()
        .map(|(name, version)| Target::Dir(self.folder(name, version)))
        .collect();
        targets.push(Target::File(self.folder(PANEL, 1).join("entries")));
        targets
    }

    fn apply_palette(&self, theme: &Theme) -> Result<()> {
        let palette = &theme.palette;
        let background = Theme::color(&palette.background);
        let dark = is_dark(background);
        let (builder_id, theme_id) = if dark {
            (cosmic_theme::DARK_THEME_BUILDER_ID, cosmic_theme::DARK_THEME_ID)
        } else {
            (cosmic_theme::LIGHT_THEME_BUILDER_ID, cosmic_theme::LIGHT_THEME_ID)
        };
        let builder_config = self.config(builder_id, ThemeBuilder::VERSION)?;
        // Keep the user's spacing, fonts and corners; only colors change.
        let fallback = if dark { ThemeBuilder::dark() } else { ThemeBuilder::light() };
        let current = if builder_config.get::<cosmic_theme::CosmicPalette>("palette").is_ok() {
            ThemeBuilder::get_entry(&builder_config).unwrap_or_else(|(_, partial)| partial)
        } else {
            fallback
        };
        let builder = current
            .bg_color(rgba(background))
            .primary_container_bg(rgba(Theme::color(&palette.surface)))
            .accent(rgb(Theme::color(&palette.accent)))
            .text_tint(rgb(Theme::color(&palette.text)))
            .neutral_tint(rgb(Theme::color(&palette.surface)));
        builder.write_entry(&builder_config).map_err(msg)?;
        builder
            .build()
            .write_entry(&self.config(theme_id, CosmicColors::VERSION)?)
            .map_err(msg)?;
        let mode = self.config(MODE, ThemeMode::VERSION)?;
        mode.set("is_dark", dark).map_err(msg)?;
        mode.set("auto_switch", false).map_err(msg)?;
        Ok(())
    }

    fn hide_dock(&self) -> Result<()> {
        let panel = self.config(PANEL, 1)?;
        let entries: Vec<String> = panel
            .get("entries")
            .unwrap_or_else(|_| vec!["Panel".into(), "Dock".into()]);
        let without: Vec<&String> = entries.iter().filter(|name| *name != "Dock").collect();
        panel.set("entries", without).map_err(msg)
    }
}

impl Platform for Cosmic {
    fn apply(&self, theme: &Theme, snapshot: &Snapshot) -> Result<()> {
        snapshot.capture(&self.targets())?;
        self.apply_palette(theme)?;
        self.hide_dock()
    }

    fn favorites(&self) -> Vec<String> {
        self.config(APP_LIST, 1)
            .ok()
            .and_then(|config| config.get("favorites").ok())
            .unwrap_or_default()
    }
}

fn is_dark(color: Rgba) -> bool {
    0.299 * f32::from(color.0) + 0.587 * f32::from(color.1) + 0.114 * f32::from(color.2) < 128.0
}

fn rgb(color: Rgba) -> Srgb {
    Srgb::new(color.0, color.1, color.2).into_format()
}

fn rgba(color: Rgba) -> Srgba {
    let c = rgb(color);
    Srgba::new(c.red, c.green, c.blue, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::BUILTIN;
    use std::{collections::BTreeMap, fs, path::Path};

    fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut found = BTreeMap::new();
        for entry in fs::read_dir(root).into_iter().flatten().flatten() {
            if entry.path().is_dir() {
                found.extend(files(&entry.path()));
            } else {
                found.insert(entry.path(), fs::read(entry.path()).unwrap());
            }
        }
        found
    }

    #[test]
    fn applies_every_theme_and_restores_byte_for_byte() {
        let temp = tempfile::tempdir().unwrap();
        let dirs = Dirs::under(temp.path());
        let cosmic = Cosmic::isolated(&dirs);
        let entries = cosmic.folder(PANEL, 1).join("entries");
        fs::create_dir_all(entries.parent().unwrap()).unwrap();
        fs::write(&entries, "[\n    \"Panel\",\n    \"Dock\",\n]").unwrap();
        let before = files(&dirs.config);

        let snapshot = Snapshot::new(dirs.snapshot_dir());
        for (_, text) in BUILTIN {
            let theme = Theme::parse(text, Path::new("")).unwrap();
            cosmic.apply(&theme, &snapshot).unwrap();
            assert!(!fs::read_to_string(&entries).unwrap().contains("Dock"));
        }
        assert!(files(&dirs.config).len() > 20);

        cosmic.restore(&snapshot).unwrap();
        assert_eq!(files(&dirs.config), before);
    }
}
