use super::{guards::Guards, is_folder::is_folder};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

impl Guards<'_> {
    pub(super) fn write_link(&mut self, path: &Path, target: &[u8]) -> io::Result<PathBuf> {
        let target = target_path(target)?;
        let path = self.resolve(path, false)?;
        self.parents(&path)?;
        if is_folder(self, &path) {
            return Err(ErrorKind::IsADirectory.into());
        }
        self.files.remove(&path);
        self.marks.remove(&path);
        self.links.insert(path.clone(), target);
        self.stamp(&path);
        Ok(path)
    }
}

#[cfg(unix)]
fn target_path(target: &[u8]) -> io::Result<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    Ok(std::ffi::OsStr::from_bytes(target).into())
}

#[cfg(not(unix))]
fn target_path(target: &[u8]) -> io::Result<PathBuf> {
    String::from_utf8(target.to_vec())
        .map(PathBuf::from)
        .map_err(|error| io::Error::new(ErrorKind::InvalidData, error))
}
