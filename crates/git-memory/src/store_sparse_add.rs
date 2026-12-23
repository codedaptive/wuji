use crate::store::Store;
use std::path::Path;
use wuji_types::GitError;

impl Store {
    pub(crate) fn sparse_add(&mut self, folder: &Path, paths: &[String]) -> Result<(), GitError> {
        let mut combined = self.folder(folder)?.sparse.clone().unwrap_or_default();
        combined.extend_from_slice(paths);
        self.sparse_set(folder, &combined)
    }
}
