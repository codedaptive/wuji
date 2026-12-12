use crate::in_folder::in_folder;
use crate::{Git, GitError};
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;

impl Git {
    pub fn is_sparse(&self, folder: &Path) -> Result<bool, GitError> {
        in_folder(folder, || GitVcs::default().is_sparse(folder))
    }
}
