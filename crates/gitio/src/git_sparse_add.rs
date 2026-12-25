use crate::in_folder::in_folder;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;
use wuji_types::GitError;

pub(crate) fn git_sparse_add(git: &Git, folder: &Path, paths: &[String]) -> Result<(), GitError> {
    in_folder(folder, || GitVcs::default().add_paths(folder, paths))
}
