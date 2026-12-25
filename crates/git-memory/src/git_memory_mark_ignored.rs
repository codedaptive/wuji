use crate::GitMemory;
use std::path::Path;
use wuji_types::GitError;

impl GitMemory {
    pub fn mark_ignored(&self, folder: &Path, path: &str) -> Result<(), GitError> {
        let mut store = self.lock();
        let key = self.folder_key(&store, folder);
        store.folder_mut(&key)?.ignored.push(path.into());
        Ok(())
    }
}
