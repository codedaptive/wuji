use crate::in_folder::in_folder;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;
use wuji_types::GitError;

impl Git {
    pub fn is_sparse(&self, folder: &Path) -> Result<bool, GitError> {
        in_folder(folder, || GitVcs::default().is_sparse(folder))
    }
}
