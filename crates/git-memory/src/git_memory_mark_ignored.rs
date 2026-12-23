use crate::GitMemory;
use std::path::Path;
use wuji_types::GitError;

impl GitMemory {
    pub fn mark_ignored(&self, folder: &Path, path: &str) -> Result<(), GitError> {
        self.lock().folder_mut(folder)?.ignored.push(path.into());
        Ok(())
    }
}
