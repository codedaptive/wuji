use crate::in_folder::in_folder;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;
use wuji_types::GitError;

pub(crate) fn git_sparse_off(git: &Git, folder: &Path) -> Result<(), GitError> {
    in_folder(folder, || GitVcs::default().sparse_off(folder))
}
