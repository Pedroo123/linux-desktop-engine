use std::{
    fs,
    path::{Component, Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{
    color::Rgba,
    error::{Error, Result, msg},
    paths::Dirs,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Theme {
    pub id: String,
    pub name: String,
    pub palette: Palette,
    #[serde(default)]
    pub dock: DockStyle,
    #[serde(default)]
    pub pet: PetStyle,
    pub wallpaper: WallpaperSpec,
    /// Folder that relative asset paths resolve against.
    #[serde(skip)]
    pub root: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Palette {
    pub background: String,
    pub surface: String,
    pub text: String,
    pub accent: String,
    pub accent_alt: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Position {
    #[default]
    Bottom,
    Top,
    Left,
    Right,
}

impl Position {
    pub fn is_vertical(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DockStyle {
    pub position: Position,
    pub icon_size: u32,
    pub spacing: u32,
    pub opacity: f32,
    pub radius: u32,
}

impl Default for DockStyle {
    fn default() -> Self {
        Self { position: Position::Bottom, icon_size: 44, spacing: 8, opacity: 0.92, radius: 18 }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PetKind {
    #[default]
    Dog,
    Bee,
    Cat,
    Bunny,
    Ghost,
    /// A user-supplied horizontal sprite strip.
    Sheet,
    None,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PetStyle {
    pub kind: PetKind,
    pub beanie: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sheet: Option<String>,
    /// Number of equally wide frames in `sheet`.
    pub frames: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SceneKind {
    Beach,
    Snow,
    Sunflower,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Particles {
    Snow,
    Petals,
    Bubbles,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub image: String,
    /// Horizontal scroll in canvas pixels per second.
    #[serde(default)]
    pub scroll: f32,
    /// Side-to-side sway amplitude in canvas pixels.
    #[serde(default)]
    pub sway: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum WallpaperSpec {
    Scene {
        scene: SceneKind,
    },
    /// A video or GIF file.
    Video {
        path: String,
    },
    Layers {
        layers: Vec<Layer>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        particles: Option<Particles>,
    },
}

pub const BUILTIN: [(&str, &str); 3] = [
    ("summer", include_str!("../themes/summer/theme.toml")),
    ("winter", include_str!("../themes/winter/theme.toml")),
    ("spring", include_str!("../themes/spring/theme.toml")),
];

pub fn is_builtin(id: &str) -> bool {
    BUILTIN.iter().any(|(builtin, _)| *builtin == id)
}

/// Ids become folder names, so only a safe alphabet is accepted.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

impl Theme {
    pub fn parse(text: &str, root: &Path) -> Result<Self> {
        let mut theme: Self = toml::from_str(text).map_err(msg)?;
        theme.root = root.to_path_buf();
        theme.validate()?;
        Ok(theme)
    }

    pub fn validate(&self) -> Result<()> {
        if !valid_id(&self.id) {
            return Err(Error::Message(format!("invalid theme id: {:?}", self.id)));
        }
        let p = &self.palette;
        for color in [&p.background, &p.surface, &p.text, &p.accent, &p.accent_alt] {
            if Rgba::parse(color).is_none() {
                return Err(Error::Message(format!("invalid color: {color:?}")));
            }
        }
        if !(16..=128).contains(&self.dock.icon_size)
            || self.dock.spacing > 64
            || self.dock.radius > 64
            || !(0.1..=1.0).contains(&self.dock.opacity)
        {
            return Err(Error::Message("dock values out of range".into()));
        }
        for asset in self.assets() {
            if !is_relative_inside(Path::new(asset)) {
                return Err(Error::Message(format!("asset path leaves the theme folder: {asset}")));
            }
        }
        Ok(())
    }

    fn assets(&self) -> Vec<&str> {
        let mut assets: Vec<&str> = self.pet.sheet.iter().map(String::as_str).collect();
        match &self.wallpaper {
            WallpaperSpec::Scene { .. } => {}
            WallpaperSpec::Video { path } => assets.push(path),
            WallpaperSpec::Layers { layers, .. } => {
                assets.extend(layers.iter().map(|layer| layer.image.as_str()))
            }
        }
        assets
    }

    pub fn asset(&self, relative: &str) -> PathBuf {
        self.root.join(relative)
    }

    pub fn color(text: &str) -> Rgba {
        Rgba::parse(text).unwrap_or(Rgba::rgb(0x808080))
    }

    /// Saves a user theme into its own folder.
    pub fn save(&mut self, dirs: &Dirs) -> Result<()> {
        self.validate()?;
        if is_builtin(&self.id) {
            return Err(Error::Message("built-in themes cannot be overwritten".into()));
        }
        self.root = dirs.user_themes().join(&self.id);
        fs::create_dir_all(&self.root)?;
        fs::write(self.root.join("theme.toml"), toml::to_string_pretty(self).map_err(msg)?)?;
        Ok(())
    }
}

/// Turns a display name into a folder-safe theme id.
pub fn slug(name: &str) -> String {
    let mut id = String::new();
    for c in name.chars().map(|c| c.to_ascii_lowercase()) {
        if c.is_ascii_alphanumeric() {
            id.push(c);
        } else if !id.is_empty() && !id.ends_with('-') {
            id.push('-');
        }
    }
    id.truncate(64);
    let id = id.trim_end_matches('-').to_owned();
    if id.is_empty() || is_builtin(&id) { format!("my-{id}theme") } else { id }
}

impl Theme {
    /// Styling for the dock, built only from validated colors and numbers.
    pub fn dock_css(&self) -> String {
        let p = &self.palette;
        let dock = &self.dock;
        let surface = Self::color(&p.surface);
        format!(
            "window.lde-dock, window.lde-wallpaper {{ background: transparent; }}\n\
             .dock {{ background: rgba({r}, {g}, {b}, {opacity}); color: {text}; border-radius: {radius}px; \
             padding: {spacing}px; border: 2px solid {accent}; }}\n\
             .dock button {{ background: transparent; border: none; box-shadow: none; padding: 4px; \
             min-width: 0; min-height: 0; color: {text}; border-radius: {inner}px; }}\n\
             .dock button:hover {{ background: alpha({accent}, 0.28); }}\n\
             .dock .indicator {{ min-width: 6px; min-height: 4px; border-radius: 2px; }}\n\
             .dock .running .indicator {{ background: {accent}; }}\n\
             .dock .stats {{ font-size: 11px; font-weight: bold; font-feature-settings: \"tnum\"; }}\n\
             .dock .active .indicator {{ min-width: 16px; background: {alt}; }}\n\
             .dock separator {{ background: alpha({text}, 0.3); margin: 4px; }}\n\
             popover.lde-popover > contents, popover.lde-popover > arrow {{ background: {background}; color: {text}; border: 2px solid {accent}; }}\n\
             popover.lde-popover > contents {{ border-radius: 18px; padding: 14px; }}\n\
             popover.lde-popover .lde-section {{ font-size: 11px; font-weight: bold; letter-spacing: 1px; opacity: 0.65; margin-top: 8px; }}\n\
             popover.lde-popover .lde-small {{ font-size: 12px; opacity: 0.75; }}\n\
             popover.lde-popover .lde-stars {{ font-size: 12px; font-weight: bold; color: {alt}; }}\n\
             popover.lde-popover .lde-dot {{ min-width: 7px; min-height: 7px; border-radius: 4px; background: {accent}; }}\n\
             popover.lde-popover button.lde-card {{ background: {surface}; color: {text}; border-radius: 10px; padding: 7px 10px; font-weight: normal; }}\n\
             popover.lde-popover button.lde-card:hover {{ background: mix({surface}, {accent}, 0.3); }}\n\
             popover.lde-popover button.lde-open {{ background: {accent}; color: {background}; border-radius: 10px; padding: 7px; margin-top: 8px; font-weight: bold; }}\n",
            r = surface.0,
            g = surface.1,
            b = surface.2,
            opacity = dock.opacity,
            radius = dock.radius,
            inner = dock.radius / 2,
            spacing = dock.spacing,
            text = p.text,
            accent = p.accent,
            alt = p.accent_alt,
            background = p.background,
            surface = p.surface,
        )
    }
}

pub fn is_relative_inside(path: &Path) -> bool {
    !path.as_os_str().is_empty()
        && path.components().all(|part| matches!(part, Component::Normal(_)))
}

/// Built-in themes followed by the user's own, skipping unreadable ones.
pub fn all(dirs: &Dirs) -> Vec<Theme> {
    let mut themes: Vec<Theme> = BUILTIN
        .iter()
        .filter_map(|(_, text)| Theme::parse(text, Path::new("")).ok())
        .collect();
    let mut custom: Vec<Theme> = fs::read_dir(dirs.user_themes())
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let root = entry.path();
            let text = fs::read_to_string(root.join("theme.toml")).ok()?;
            let theme = Theme::parse(&text, &root).ok()?;
            (!is_builtin(&theme.id)).then_some(theme)
        })
        .collect();
    custom.sort_by(|a, b| a.name.cmp(&b.name));
    themes.extend(custom);
    themes
}

pub fn find(dirs: &Dirs, id: &str) -> Result<Theme> {
    all(dirs)
        .into_iter()
        .find(|theme| theme.id == id)
        .ok_or_else(|| Error::Message(format!("theme not found: {id}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_themes_parse() {
        for (id, text) in BUILTIN {
            assert_eq!(Theme::parse(text, Path::new("")).unwrap().id, id);
        }
    }

    #[test]
    fn rejects_escaping_assets_and_bad_ids() {
        let base = Theme::parse(BUILTIN[0].1, Path::new("")).unwrap();
        for path in ["../x.mp4", "/etc/passwd", ""] {
            let mut theme = base.clone();
            theme.wallpaper = WallpaperSpec::Video { path: path.into() };
            assert!(theme.validate().is_err(), "{path}");
        }
        let mut theme = base;
        theme.id = "../evil".into();
        assert!(theme.validate().is_err());
    }

    #[test]
    fn makes_safe_ids() {
        assert_eq!(slug("  My Cool/../Theme! "), "my-cool-theme");
        for name in ["", "Summer", "日本", &"x".repeat(200)] {
            assert!(valid_id(&slug(name)) && !is_builtin(&slug(name)), "{name}");
        }
    }

    #[test]
    fn saves_and_lists_custom_themes() {
        let temp = tempfile::tempdir().unwrap();
        let dirs = Dirs::under(temp.path());
        let mut theme = Theme::parse(BUILTIN[0].1, Path::new("")).unwrap();
        assert!(theme.save(&dirs).is_err());
        theme.id = "mine".into();
        theme.save(&dirs).unwrap();
        assert_eq!(find(&dirs, "mine").unwrap(), theme);
        assert_eq!(all(&dirs).len(), 4);
    }
}
