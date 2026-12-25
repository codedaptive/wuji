use crate::in_folder::in_folder;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;
use wuji_types::GitError;

impl Git {
    pub fn sparse_off(&self, folder: &Path) -> Result<(), GitError> {
        in_folder(folder, || GitVcs::default().sparse_off(folder))
    }
}
