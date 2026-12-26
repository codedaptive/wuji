use crate::{store::Store, GitMemory};
use std::path::{Path, PathBuf};

impl GitMemory {
    pub(crate) fn worktree_key(&self, store: &Store, folder: &Path) -> PathBuf {
        if store.folders.contains_key(folder) {
            return folder.to_owned();
        }
        if let Some(files) = &self.files {
            let real = files.0.realpath_forgiving(folder);
            if store.folders.contains_key(&real) {
                return real;
            }
        }
        folder.to_owned()
    }
}
