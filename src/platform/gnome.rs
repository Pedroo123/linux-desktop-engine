//! GNOME: colors are set with `gsettings` and a `gtk.css` override. Window
//! placement is done by the companion Shell extension in `gnome-extension/`.

use std::{collections::BTreeMap, fs, path::PathBuf, process::Command};

use super::Platform;
use crate::{
    color::Rgba,
    error::{Result, msg},
    paths::{APP, Dirs},
    snapshot::{Snapshot, Target},
    theme::Theme,
};

pub const EXTENSION: &str = "linux-desktop-engine@pedroo123.github.io";
const INTERFACE: &str = "org.gnome.desktop.interface";
const SHELL: &str = "org.gnome.shell";
const SYSTEM_DOCKS: [&str; 2] = ["ubuntu-dock@ubuntu.com", "dash-to-dock@micxgx.gmail.com"];

pub struct Gnome {
    config_home: PathBuf,
    saved: PathBuf,
}

impl Gnome {
    pub fn new(dirs: &Dirs) -> Self {
        Self {
            config_home: dirs.config.clone(),
            saved: dirs.state.join(APP).join("gsettings.json"),
        }
    }

    fn hidden_docks(&self) -> PathBuf {
        self.saved.with_file_name("hidden-docks")
    }

    fn css_files(&self) -> [PathBuf; 2] {
        ["gtk-3.0", "gtk-4.0"].map(|folder| self.config_home.join(folder).join("gtk.css"))
    }

    /// Changes a setting after remembering its original value.
    fn set(&self, schema: &str, key: &str, value: &str) -> Result<()> {
        let mut saved: BTreeMap<String, String> = match fs::read(&self.saved) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(msg)?,
            Err(_) => BTreeMap::new(),
        };
        let name = format!("{schema} {key}");
        if !saved.contains_key(&name) {
            saved.insert(name, gsettings(&["get", schema, key])?);
            if let Some(parent) = self.saved.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&self.saved, serde_json::to_vec_pretty(&saved).map_err(msg)?)?;
        }
        gsettings(&["set", schema, key, value]).map(drop)
    }
}

fn gsettings(args: &[&str]) -> Result<String> {
    let output = Command::new("gsettings").args(args).output()?;
    if !output.status.success() {
        return Err(msg(String::from_utf8_lossy(&output.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// The closest of GNOME 47's fixed accent colors.
pub fn accent_name(color: Rgba) -> &'static str {
    const ACCENTS: [(&str, u32); 9] = [
        ("blue", 0x3584e4),
        ("teal", 0x2190a4),
        ("green", 0x3a944a),
        ("yellow", 0xc88800),
        ("orange", 0xed5b00),
        ("red", 0xe62d42),
        ("pink", 0xd56199),
        ("purple", 0x9141ac),
        ("slate", 0x6f8396),
    ];
    let distance = |value: u32| {
        let other = Rgba::rgb(value);
        let d = |a: u8, b: u8| (i32::from(a) - i32::from(b)).pow(2);
        d(color.0, other.0) + d(color.1, other.1) + d(color.2, other.2)
    };
    ACCENTS.into_iter().min_by_key(|(_, value)| distance(*value)).map_or("blue", |(name, _)| name)
}

/// Named colors understood by libadwaita and GTK 3 themes.
pub fn gtk_css(theme: &Theme) -> String {
    let p = &theme.palette;
    format!(
        "/* Written by linux-desktop-engine; \"Restore my desktop\" removes it. */\n\
         @define-color accent_color {accent};\n\
         @define-color accent_bg_color {accent};\n\
         @define-color window_bg_color {bg};\n\
         @define-color window_fg_color {text};\n\
         @define-color view_bg_color {bg};\n\
         @define-color view_fg_color {text};\n\
         @define-color headerbar_bg_color {surface};\n\
         @define-color headerbar_fg_color {text};\n\
         @define-color theme_bg_color {bg};\n\
         @define-color theme_fg_color {text};\n\
         @define-color theme_selected_bg_color {accent};\n",
        accent = p.accent,
        bg = p.background,
        surface = p.surface,
        text = p.text,
    )
}

impl Platform for Gnome {
    fn apply(&self, theme: &Theme, snapshot: &Snapshot) -> Result<()> {
        if let Some(parent) = self.saved.parent() {
            fs::create_dir_all(parent)?;
        }
        let css = self.css_files();
        snapshot.capture(&css.clone().map(Target::File))?;
        for path in css {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(path, gtk_css(theme))?;
        }
        let background = Theme::color(&theme.palette.background);
        let dark = u32::from(background.0) + u32::from(background.1) + u32::from(background.2) < 384;
        self.set(INTERFACE, "color-scheme", if dark { "'prefer-dark'" } else { "'prefer-light'" })?;
        // Only exists from GNOME 47.
        let accent = accent_name(Theme::color(&theme.palette.accent));
        if gsettings(&["get", INTERFACE, "accent-color"]).is_ok() {
            self.set(INTERFACE, "accent-color", &format!("'{accent}'"))?;
        }
        let active = Command::new("gnome-extensions").args(["list", "--enabled"]).output();
        let active = active.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
        let mut hidden = fs::read_to_string(self.hidden_docks()).unwrap_or_default();
        for dock in SYSTEM_DOCKS {
            if active.lines().any(|line| line == dock) {
                let _ = Command::new("gnome-extensions").args(["disable", dock]).status();
                hidden.push_str(&format!("{dock}\n"));
                fs::write(self.hidden_docks(), &hidden)?;
            }
        }
        let enabled = Command::new("gnome-extensions").args(["enable", EXTENSION]).status();
        if !enabled.is_ok_and(|status| status.success()) {
            return Err(msg(
                "colors applied, but the Desktop Engine GNOME extension is not loaded yet: \
                 log out and back in, then apply the theme again",
            ));
        }
        Ok(())
    }

    fn restore(&self, snapshot: &Snapshot) -> Result<()> {
        let _ = Command::new("gnome-extensions").args(["disable", EXTENSION]).status();
        if let Ok(hidden) = fs::read_to_string(self.hidden_docks()) {
            for dock in hidden.lines() {
                let _ = Command::new("gnome-extensions").args(["enable", dock]).status();
            }
            fs::remove_file(self.hidden_docks())?;
        }
        if let Ok(bytes) = fs::read(&self.saved) {
            let saved: BTreeMap<String, String> = serde_json::from_slice(&bytes).map_err(msg)?;
            for (name, value) in saved {
                if let Some((schema, key)) = name.split_once(' ') {
                    gsettings(&["set", schema, key, &value])?;
                }
            }
            fs::remove_file(&self.saved)?;
        }
        snapshot.restore()
    }

    fn favorites(&self) -> Vec<String> {
        let list = gsettings(&["get", SHELL, "favorite-apps"]).unwrap_or_default();
        list.split('\'')
            .skip(1)
            .step_by(2)
            .map(|id| id.trim_end_matches(".desktop").to_owned())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_near_accents() {
        assert_eq!(accent_name(Rgba::rgb(0x0f9fb0)), "teal");
        assert_eq!(accent_name(Rgba::rgb(0x4a8c2a)), "green");
    }
}
