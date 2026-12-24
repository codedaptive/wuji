use super::{guards::Guards, is_folder::is_folder};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

impl Guards<'_> {
    pub(super) fn write_file(&mut self, path: &Path, bytes: &[u8]) -> io::Result<PathBuf> {
        let path = self.resolve(path, false)?;
        self.parents(&path)?;
        if is_folder(self, &path) {
            return Err(ErrorKind::IsADirectory.into());
        }
        self.links.remove(&path);
        self.files.insert(path.clone(), bytes.to_vec());
        self.stamp(&path);
        Ok(path)
    }
}
