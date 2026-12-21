use crate::strip_verbatim::strip_verbatim;
use std::path::{Path, PathBuf};

pub fn git_path(path: &Path) -> PathBuf {
    match path.to_str().filter(|_| cfg!(windows)).and_then(strip_verbatim) {
        Some(text) => PathBuf::from(text),
        None => path.to_path_buf(),
    }
}
