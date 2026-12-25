use crate::store::Store;
use std::path::{Path, PathBuf};

impl Store {
    pub(crate) fn common_dir(&self, top: &Path) -> PathBuf {
        if self.bare { top.to_owned() } else { top.join(".git") }
    }
}
