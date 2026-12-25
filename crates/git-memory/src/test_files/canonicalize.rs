use super::guards::Guards;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

impl Guards<'_> {
    pub(super) fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        if path.as_os_str().is_empty() {
            return Err(ErrorKind::NotFound.into());
        }
        self.canonical(path)
    }
}
