use crate::store::Store;
use std::path::{Path, PathBuf};
use wuji_types::GitError;

impl Store {
    pub(crate) fn git_dir(&self, top: &Path, folder: &Path) -> Result<PathBuf, GitError> {
        let root = self.folders.keys()
            .filter(|path| folder.starts_with(path))
            .max_by_key(|path| path.components().count())
            .ok_or_else(|| GitError::refusal(vec![], format!("not a git repository: {}", folder.display())))?;
        Ok(self.admin_dir(top, root).unwrap_or_else(|| top.join(".git")))
    }
}
