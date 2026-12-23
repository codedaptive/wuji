use crate::store::Store;
use std::path::{Path, PathBuf};

impl Store {
    pub(crate) fn admin_dir(&self, top: &Path, folder: &Path) -> Option<PathBuf> {
        let name = self.folders.get(folder)?.admin.as_ref()?;
        Some(top.join(".git/worktrees").join(name))
    }
}
