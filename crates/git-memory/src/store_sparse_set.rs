use crate::store::Store;
use crate::valid_path::valid_path;
use std::path::Path;
use wuji_types::GitError;

impl Store {
    pub(crate) fn sparse_set(&mut self, folder: &Path, paths: &[String]) -> Result<(), GitError> {
        if let Some(path) = paths.iter().find(|path| !valid_path(path)) {
            return Err(GitError::refusal(vec![], format!("invalid path: {path}")));
        }
        let mut sorted = paths.to_vec();
        sorted.sort();
        sorted.dedup();
        self.folder_mut(folder)?.sparse = Some(sorted);
        Ok(())
    }
}
