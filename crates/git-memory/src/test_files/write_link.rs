use super::{guards::Guards, is_folder::is_folder};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use wuji_types::link_target_path;

impl Guards<'_> {
    pub(super) fn write_link(&mut self, path: &Path, target: &[u8]) -> io::Result<PathBuf> {
        let target = link_target_path(target)?;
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
