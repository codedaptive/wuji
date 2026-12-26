use super::{guards::Guards, has_children::has_children};
use std::io::{self, ErrorKind};
use std::path::Path;

impl Guards<'_> {
    pub(super) fn remove_dir(&mut self, path: &Path) -> io::Result<()> {
        let path = self.resolve(path, false)?;
        if self.files.contains_key(&path) || self.links.contains_key(&path) {
            return Err(ErrorKind::NotADirectory.into());
        }
        if has_children(self, &path) {
            return Err(ErrorKind::DirectoryNotEmpty.into());
        }
        if !self.dirs.remove(&path) {
            return Err(ErrorKind::NotFound.into());
        }
        self.stamps.remove(&path);
        self.unreadable.retain(|key| !key.starts_with(&path));
        Ok(())
    }
}
