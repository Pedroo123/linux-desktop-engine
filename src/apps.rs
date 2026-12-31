//! Installed applications, read from `.desktop` files.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use crate::error::{Result, msg};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopApp {
    /// File name without the `.desktop` suffix.
    pub id: String,
    pub name: String,
    pub exec: String,
    pub icon: Option<String>,
    /// `StartupWMClass`, used to match running windows.
    pub wm_class: Option<String>,
}

impl DesktopApp {
    pub fn launch(&self) -> Result<()> {
        let args = command_line(&self.exec)?;
        let (program, args) = args.split_first().ok_or_else(|| msg("empty Exec line"))?;
        let mut command = if crate::paths::in_flatpak() {
            let mut command = Command::new("flatpak-spawn");
            command.arg("--host").arg(program);
            command
        } else {
            Command::new(program)
        };
        let mut child = crate::tuning::clean(&mut command)
            .args(args)
            .stdin(Stdio::null())
            .spawn()?;
        // Reap it when it exits so no zombie is left behind.
        std::thread::spawn(move || child.wait());
        Ok(())
    }

    /// Whether a window with this app id belongs to this app.
    pub fn owns(&self, app_id: &str) -> bool {
        self.id.eq_ignore_ascii_case(app_id)
            || self.wm_class.as_deref().is_some_and(|class| class.eq_ignore_ascii_case(app_id))
    }
}

/// Folders in priority order: the user's own entries shadow system ones.
fn folders() -> Vec<PathBuf> {
    let dirs = crate::paths::Dirs::from_env();
    let mut folders = vec![dirs.data.join("applications")];
    let system = std::env::var("XDG_DATA_DIRS")
        .unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    folders.extend(system.split(':').filter(|d| !d.is_empty()).map(|d| Path::new(d).join("applications")));
    if crate::paths::in_flatpak() {
        folders.push("/run/host/usr/share/applications".into());
        folders.push("/var/lib/flatpak/exports/share/applications".into());
    }
    folders
}

pub fn discover() -> Vec<DesktopApp> {
    let mut seen = HashMap::new();
    for folder in folders() {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "desktop")
                && let Some(id) = path.file_stem().map(|s| s.to_string_lossy().into_owned())
            {
                // A hidden entry still shadows lower-priority ones.
                seen.entry(id).or_insert_with(|| parse(&path));
            }
        }
    }
    let mut apps: Vec<DesktopApp> = seen.into_values().flatten().collect();
    apps.sort_by_key(|app| app.name.to_lowercase());
    apps
}

pub fn parse(path: &Path) -> Option<DesktopApp> {
    let contents = fs::read_to_string(path).ok()?;
    let mut values = HashMap::new();
    let mut in_entry = false;
    for line in contents.lines().map(str::trim) {
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
        } else if in_entry
            && !line.starts_with('#')
            && let Some((key, value)) = line.split_once('=')
        {
            values.insert(key.trim(), value.trim());
        }
    }
    let flag = |key| values.get(key) == Some(&"true");
    if values.get("Type") != Some(&"Application") || flag("Hidden") || flag("NoDisplay") {
        return None;
    }
    let get = |key| values.get(key).filter(|v| !v.is_empty()).map(|v| (*v).to_owned());
    Some(DesktopApp {
        id: path.file_stem()?.to_string_lossy().into_owned(),
        name: get("Name")?,
        exec: get("Exec")?,
        icon: get("Icon"),
        wm_class: get("StartupWMClass"),
    })
}

/// Splits an `Exec` line, dropping field codes such as `%U`.
fn command_line(exec: &str) -> Result<Vec<String>> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut quoted = false;
    let mut chars = exec.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                quoted = !quoted;
                word.get_or_insert_default();
            }
            '\\' => word.get_or_insert_default().extend(chars.next()),
            '%' => {
                if chars.next() == Some('%') {
                    word.get_or_insert_default().push('%');
                }
            }
            c if c.is_whitespace() && !quoted => words.extend(word.take()),
            c => word.get_or_insert_default().push(c),
        }
    }
    words.extend(word);
    if quoted {
        return Err(msg(format!("unbalanced quotes in Exec line: {exec}")));
    }
    Ok(words)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_entries_and_exec_lines() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("org.example.Editor.desktop");
        fs::write(&path, "[Desktop Entry]\nType=Application\nName=Editor\nExec=ed %F\n[Desktop Action x]\nName=Other\n").unwrap();
        let app = parse(&path).unwrap();
        assert_eq!((app.name.as_str(), app.id.as_str()), ("Editor", "org.example.Editor"));
        assert!(app.owns("org.example.editor"));
        assert_eq!(command_line("\"/opt/a b/x\" --p=100%% %U").unwrap(), ["/opt/a b/x", "--p=100%"]);
        assert!(command_line("x \"oops").is_err());
        fs::write(&path, "[Desktop Entry]\nType=Link\nName=Docs\n").unwrap();
        assert!(parse(&path).is_none());
    }
}
