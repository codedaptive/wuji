use crate::in_folder::in_folder;
use crate::{Git, GitError};
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;

impl Git {
    pub fn sparse_off(&self, folder: &Path) -> Result<(), GitError> {
        in_folder(folder, || GitVcs::default().sparse_off(folder))
    }
}
