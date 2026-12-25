//! Sharing a theme folder as a zip file.

use std::{
    fs::{self, File},
    io::{Read, Write},
    path::Path,
};

use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

use crate::{
    error::{Error, Result, msg},
    paths::Dirs,
    theme::{Theme, is_builtin, is_relative_inside},
};

const MAX_FILES: usize = 200;
const MAX_BYTES: u64 = 512 * 1024 * 1024;

pub fn export(theme: &Theme, archive: &Path) -> Result<()> {
    if is_builtin(&theme.id) {
        return Err(Error::Message("built-in themes are already included in the app".into()));
    }
    let mut zip = ZipWriter::new(File::create(archive)?);
    for entry in fs::read_dir(&theme.root)? {
        let entry = entry?;
        // Themes are flat folders; links are skipped so nothing outside leaks in.
        if entry.file_type()?.is_file() {
            zip.start_file(entry.file_name().to_string_lossy(), SimpleFileOptions::default())
                .map_err(msg)?;
            std::io::copy(&mut File::open(entry.path())?, &mut zip)?;
        }
    }
    zip.finish().map_err(msg)?.flush()?;
    Ok(())
}

pub fn import(dirs: &Dirs, archive: &Path) -> Result<Theme> {
    let mut zip = ZipArchive::new(File::open(archive)?).map_err(msg)?;
    if zip.len() > MAX_FILES {
        return Err(Error::Message("theme archive has too many files".into()));
    }
    let mut manifest = String::new();
    zip.by_name("theme.toml")
        .map_err(msg)?
        .take(64 * 1024)
        .read_to_string(&mut manifest)?;
    let theme = Theme::parse(&manifest, Path::new(""))?;
    if is_builtin(&theme.id) {
        return Err(Error::Message("archive uses a built-in theme id".into()));
    }
    let destination = dirs.user_themes().join(&theme.id);
    if destination.exists() {
        return Err(Error::Message(format!("a theme named {:?} already exists", theme.id)));
    }
    let staging = dirs.user_themes().join(format!(".import-{}", theme.id));
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(&staging)?;
    let unpacked = unpack(&mut zip, &staging).and_then(|()| Ok(fs::rename(&staging, &destination)?));
    if let Err(error) = unpacked {
        let _ = fs::remove_dir_all(&staging);
        return Err(error);
    }
    Theme::parse(&manifest, &destination)
}

fn unpack(zip: &mut ZipArchive<File>, destination: &Path) -> Result<()> {
    let mut budget = MAX_BYTES;
    for index in 0..zip.len() {
        let file = zip.by_index(index).map_err(msg)?;
        let name = file.name().map_err(msg)?.into_owned();
        let path = Path::new(&name);
        if !is_relative_inside(path) || path.components().count() != 1 || !file.is_file() {
            return Err(Error::Message(format!("unsafe entry in theme archive: {name}")));
        }
        let written = std::io::copy(&mut file.take(budget + 1), &mut File::create(destination.join(path))?)?;
        budget = budget
            .checked_sub(written)
            .ok_or_else(|| Error::Message("theme archive is too large".into()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::BUILTIN;

    #[test]
    fn round_trips_and_rejects_traversal() {
        let temp = tempfile::tempdir().unwrap();
        let dirs = Dirs::under(temp.path());
        let mut theme = Theme::parse(BUILTIN[0].1, Path::new("")).unwrap();
        theme.id = "mine".into();
        theme.save(&dirs).unwrap();
        let archive = temp.path().join("mine.zip");
        export(&theme, &archive).unwrap();
        let other = Dirs::under(&temp.path().join("other"));
        assert_eq!(import(&other, &archive).unwrap().id, "mine");

        let bad = temp.path().join("bad.zip");
        let mut zip = ZipWriter::new(File::create(&bad).unwrap());
        zip.start_file("theme.toml", SimpleFileOptions::default()).unwrap();
        zip.write_all(toml::to_string(&theme).unwrap().as_bytes()).unwrap();
        zip.start_file("../escape", SimpleFileOptions::default()).unwrap();
        zip.finish().unwrap();
        let third = Dirs::under(&temp.path().join("third"));
        assert!(import(&third, &bad).is_err());
        assert!(!third.user_themes().join("mine").exists());
        assert!(!third.user_themes().join("escape").exists());
    }
}
