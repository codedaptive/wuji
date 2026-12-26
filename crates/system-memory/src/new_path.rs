use crate::state::State;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

impl State {
    pub fn new_path(&self, path: &Path) -> io::Result<PathBuf> {
        let path = self.resolve(path, false)?;
        if let Some(parent) = path.parent() {
            self.refuse_marked(parent)?;
        }
        if self.tree.contains_key(&path) {
            return Err(ErrorKind::AlreadyExists.into());
        }
        if path.parent().is_some_and(|p| !p.as_os_str().is_empty() && !self.tree.contains_key(p)) {
            return Err(ErrorKind::NotFound.into());
        }
        Ok(path)
    }
}
