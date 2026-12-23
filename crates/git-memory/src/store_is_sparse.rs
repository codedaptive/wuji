use crate::store::Store;
use std::path::Path;
use wuji_types::GitError;

impl Store {
    pub(crate) fn is_sparse(&self, folder: &Path) -> Result<bool, GitError> {
        Ok(self.folder(folder)?.sparse.is_some())
    }
}
