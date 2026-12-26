use super::{guards::Guards, is_folder::is_folder};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

impl Guards<'_> {
    pub(super) fn new_path(&self, path: &Path) -> io::Result<PathBuf> {
        let path = self.resolve(path, false)?;
        if path.ancestors().skip(1).any(|a| self.unreadable.contains(a)) {
            return Err(ErrorKind::PermissionDenied.into());
        }
        if self.files.contains_key(&path) || self.links.contains_key(&path) || is_folder(self, &path) {
            return Err(ErrorKind::AlreadyExists.into());
        }
        if path.parent().is_some_and(|p| !p.as_os_str().is_empty() && !is_folder(self, p)) {
            return Err(ErrorKind::NotFound.into());
        }
        Ok(path)
    }
}
