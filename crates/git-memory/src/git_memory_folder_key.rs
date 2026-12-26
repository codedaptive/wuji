use crate::{store::Store, GitMemory};
use std::path::{Path, PathBuf};
use wuji_types::FsEntryKind;

impl GitMemory {
    pub(crate) fn folder_key(&self, store: &Store, folder: &Path) -> PathBuf {
        let key = self.worktree_key(store, folder);
        if store.folders.contains_key(&key) {
            return key;
        }
        if let Some(files) = &self.files {
            let real = files.0.realpath_forgiving(folder);
            let exists = matches!(files.0.entry(&real), Ok(Some(facts)) if facts.kind == FsEntryKind::Folder);
            if let Some(root) = store.folder_root(&real).filter(|_| exists) {
                return root.clone();
            }
        }
        key
    }
}
