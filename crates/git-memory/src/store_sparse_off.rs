use crate::store::Store;
use std::path::Path;
use wuji_types::GitError;

impl Store {
    pub(crate) fn sparse_off(&mut self, folder: &Path) -> Result<(), GitError> {
        self.folder_mut(folder)?.sparse = None;
        Ok(())
    }
}
