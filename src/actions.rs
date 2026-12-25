//! What the chooser's buttons (and the command line) do.

use std::fs;

use crate::{
    config::Settings,
    error::Result,
    paths::Dirs,
    platform::Platform,
    snapshot::Snapshot,
    theme,
};

const ICON: &str = "io.github.pedroo123.LinuxDesktopEngine";

/// Restyles the desktop and makes the dock and wallpaper start at login.
pub fn apply(dirs: &Dirs, platform: &dyn Platform, id: &str) -> Result<()> {
    let theme = theme::find(dirs, id)?;
    let mut settings = Settings::load(dirs)?;
    // Saved first: the session should follow the choice even if a
    // desktop-specific step reports a problem.
    settings.theme = Some(theme.id.clone());
    settings.save(dirs)?;
    write_autostart(dirs)?;
    platform.apply(&theme, &Snapshot::new(dirs.snapshot_dir()))
}

/// Puts the desktop back and stops the session.
pub fn restore(dirs: &Dirs, platform: &dyn Platform) -> Result<()> {
    platform.restore(&Snapshot::new(dirs.snapshot_dir()))?;
    match fs::remove_file(dirs.autostart_file()) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error.into()),
        _ => {}
    }
    let mut settings = Settings::load(dirs)?;
    // The running session quits when it sees there is no theme.
    settings.theme = None;
    settings.save(dirs)
}

fn write_autostart(dirs: &Dirs) -> Result<()> {
    let command = match std::env::var("FLATPAK_ID") {
        Ok(id) => format!("flatpak run {id} --session"),
        Err(_) => format!("\"{}\" --session", std::env::current_exe()?.display()),
    };
    let entry = format!(
        "[Desktop Entry]\nType=Application\nName=Linux Desktop Engine dock\n\
         Exec={command}\nIcon={ICON}\nNoDisplay=true\n"
    );
    let path = dirs.autostart_file();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, entry)?;
    Ok(())
}
