use crate::{check_paths::check_paths, sparse_normalize::sparse_normalize, store::Store};
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::GitError;

impl Store {
    pub(crate) fn sparse_set(
        &mut self, files: &dyn FileSystem, folder: &Path, paths: &[String],
    ) -> Result<(), GitError> {
        check_paths(paths)?;
        let tracked = self.tracked_files(folder)?;
        let cone = sparse_normalize(&[], paths, &|path| tracked.contains(path)).map_err(|stderr| GitError {
            args: ["sparse-checkout", "set", "--cone", "--"].map(String::from).into_iter()
                .chain(paths.iter().cloned()).collect(),
            code: Some(128),
            stderr,
        })?;
        self.sparse_write(files, folder, cone)
    }
}
