use crate::{create_beside::create_beside, optional::optional, remove_file::remove_file};
use std::fs;
use std::io;
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

pub(crate) fn write_link(path: &Path, target: &[u8]) -> io::Result<()> {
    if optional(fs::symlink_metadata(path))?.is_some_and(|m| m.is_dir()) {
        return Err(io::ErrorKind::IsADirectory.into());
    }
    let target = target_path(target)?;
    let (temp, ()) = create_beside(path, |temp| symlink(&target, temp))?;
    let result = fs::rename(&temp, path);
    if result.is_err() {
        let _ = remove_file(&temp);
    }
    result
}

#[cfg(unix)]
fn target_path(target: &[u8]) -> io::Result<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    Ok(std::ffi::OsStr::from_bytes(target).into())
}

#[cfg(windows)]
fn target_path(target: &[u8]) -> io::Result<PathBuf> {
    let target = std::str::from_utf8(target).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    Ok(target.replace('/', "\\").into())
}

#[cfg(windows)]
fn symlink(target: &Path, link: &Path) -> io::Result<()> {
    use std::os::windows::fs::{symlink_dir, symlink_file};
    if link.parent().is_some_and(|parent| parent.join(target).is_dir()) {
        symlink_dir(target, link)
    } else {
        symlink_file(target, link)
    }
}
