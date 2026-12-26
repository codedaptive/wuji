use crate::store::Store;
use std::path::{Path, PathBuf};
use wuji_types::{GitError, NOT_A_REPOSITORY_STDERR};

impl Store {
    pub(crate) fn toplevel(&self, top: &Path, folder: &Path) -> Result<PathBuf, GitError> {
        let stderr = match self.folder_root(folder) {
            Some(root) if self.bare && root == top => "fatal: this operation must be run in a work tree",
            Some(root) => return Ok(root.clone()),
            None => NOT_A_REPOSITORY_STDERR,
        };
        Err(GitError {
            args: ["rev-parse", "--show-toplevel"].map(String::from).into(),
            code: Some(128),
            stderr: stderr.into(),
        })
    }
}
