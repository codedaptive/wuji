use crate::store::Store;
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::GitError;

impl Store {
    pub(crate) fn sparse_add(
        &mut self, files: &dyn FileSystem, folder: &Path, paths: &[String],
    ) -> Result<(), GitError> {
        let mut combined = self.folder(folder)?.sparse.clone().unwrap_or_default();
        combined.extend_from_slice(paths);
        self.sparse_set(files, folder, &combined)
    }
}
