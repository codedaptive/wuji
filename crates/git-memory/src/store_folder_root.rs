use crate::store::Store;
use std::path::{Path, PathBuf};

impl Store {
    pub(crate) fn folder_root(&self, folder: &Path) -> Option<&PathBuf> {
        self.folders.keys()
            .filter(|path| folder.starts_with(path))
            .max_by_key(|path| path.components().count())
    }
}
