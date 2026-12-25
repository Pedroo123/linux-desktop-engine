//! Remembers what the desktop looked like before the first change, so it can
//! be put back exactly.

use std::{
    fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::error::{Result, msg};

/// Something that is about to be modified.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Target {
    File(PathBuf),
    /// A folder whose files (not subfolders) are all managed.
    Dir(PathBuf),
}

#[derive(Debug, Serialize, Deserialize)]
struct Saved {
    target: Target,
    existed: bool,
    /// (file name inside a folder, or empty for a single file; backup name)
    files: Vec<(String, String)>,
}

pub struct Snapshot {
    dir: PathBuf,
}

impl Snapshot {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn exists(&self) -> bool {
        self.dir.join("manifest.json").is_file()
    }

    fn manifest(&self) -> Result<Vec<Saved>> {
        if !self.exists() {
            return Ok(Vec::new());
        }
        serde_json::from_slice(&fs::read(self.dir.join("manifest.json"))?).map_err(msg)
    }

    /// Records each target that has not been recorded yet. Earlier records
    /// win, so applying a second theme never overwrites the original.
    pub fn capture(&self, targets: &[Target]) -> Result<()> {
        let mut manifest = self.manifest()?;
        fs::create_dir_all(&self.dir)?;
        let mut blob = manifest.iter().map(|saved| saved.files.len()).sum::<usize>();
        for target in targets {
            if manifest.iter().any(|saved| saved.target == *target) {
                continue;
            }
            let sources: Vec<(String, PathBuf)> = match target {
                Target::File(path) if path.is_file() => vec![(String::new(), path.clone())],
                Target::File(_) => Vec::new(),
                Target::Dir(path) => files_in(path)?,
            };
            let mut files = Vec::new();
            for (name, source) in sources {
                let backup = format!("{blob}.bak");
                blob += 1;
                fs::copy(&source, self.dir.join(&backup))?;
                files.push((name, backup));
            }
            let existed = match target {
                Target::File(path) => path.is_file(),
                Target::Dir(path) => path.is_dir(),
            };
            manifest.push(Saved { target: target.clone(), existed, files });
        }
        let temporary = self.dir.join("manifest.tmp");
        fs::write(&temporary, serde_json::to_vec_pretty(&manifest).map_err(msg)?)?;
        fs::rename(temporary, self.dir.join("manifest.json"))?;
        Ok(())
    }

    /// Puts every recorded target back and forgets the snapshot.
    pub fn restore(&self) -> Result<()> {
        if !self.exists() {
            return Ok(());
        }
        for saved in self.manifest()? {
            match &saved.target {
                Target::File(path) => match saved.files.first() {
                    Some((_, backup)) => put_back(&self.dir.join(backup), path)?,
                    None => remove_if_present(path)?,
                },
                Target::Dir(path) => {
                    for (name, current) in files_in(path)? {
                        if !saved.files.iter().any(|(kept, _)| *kept == name) {
                            fs::remove_file(current)?;
                        }
                    }
                    for (name, backup) in &saved.files {
                        put_back(&self.dir.join(backup), &path.join(name))?;
                    }
                    if !saved.existed {
                        // Fails harmlessly if something else now lives there.
                        let _ = fs::remove_dir(path);
                    }
                }
            }
        }
        fs::remove_dir_all(&self.dir)?;
        Ok(())
    }
}

fn files_in(dir: &Path) -> Result<Vec<(String, PathBuf)>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry?;
        if entry.path().is_file() {
            files.push((entry.file_name().to_string_lossy().into_owned(), entry.path()));
        }
    }
    files.sort();
    Ok(files)
}

fn put_back(backup: &Path, path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(backup, path)?;
    Ok(())
}

fn remove_if_present(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_exactly_and_keeps_the_first_original() {
        let temp = tempfile::tempdir().unwrap();
        let theme = temp.path().join("theme");
        let panel = temp.path().join("entries");
        let fresh = temp.path().join("gtk.css");
        let new_dir = temp.path().join("builder");
        fs::create_dir_all(&theme).unwrap();
        fs::write(theme.join("accent"), "old").unwrap();
        fs::write(&panel, "[\"Panel\", \"Dock\"]").unwrap();
        let targets = [
            Target::Dir(theme.clone()),
            Target::File(panel.clone()),
            Target::File(fresh.clone()),
            Target::Dir(new_dir.clone()),
        ];
        let snapshot = Snapshot::new(temp.path().join("snapshot"));
        for round in ["first", "second"] {
            snapshot.capture(&targets).unwrap();
            fs::write(theme.join("accent"), round).unwrap();
            fs::write(theme.join("extra"), round).unwrap();
            fs::write(&panel, round).unwrap();
            fs::write(&fresh, round).unwrap();
            fs::create_dir_all(&new_dir).unwrap();
            fs::write(new_dir.join("k"), round).unwrap();
        }
        snapshot.restore().unwrap();
        assert_eq!(fs::read_to_string(theme.join("accent")).unwrap(), "old");
        assert_eq!(fs::read_to_string(&panel).unwrap(), "[\"Panel\", \"Dock\"]");
        assert!(!theme.join("extra").exists() && !fresh.exists() && !new_dir.exists());
        assert!(!snapshot.exists());
    }
}
