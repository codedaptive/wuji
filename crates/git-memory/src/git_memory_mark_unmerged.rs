use crate::GitMemory;
use std::path::Path;
use wuji_types::GitError;

impl GitMemory {
    pub fn mark_unmerged(&self, folder: &Path, paths: &[&str]) -> Result<(), GitError> {
        let mut store = self.lock();
        let unmerged = &mut store.folder_mut(folder)?.unmerged;
        unmerged.extend(paths.iter().copied().map(String::from));
        unmerged.sort_unstable();
        unmerged.dedup();
        Ok(())
    }
}
