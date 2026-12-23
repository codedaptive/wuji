use crate::store::Store;
use std::path::{Path, PathBuf};
use wuji_types::GitError;

impl Store {
    pub(crate) fn sparse_list(&self, folder: &Path) -> Result<Vec<PathBuf>, GitError> {
        let paths = self.folder(folder)?.sparse.as_ref().ok_or_else(|| GitError {
            args: vec![], code: Some(128), stderr: format!("{} is not sparse", folder.display()),
        })?;
        Ok(paths.iter().map(PathBuf::from).collect())
    }
}
