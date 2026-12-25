use crate::in_folder::in_folder;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;
use wuji_types::GitError;

pub(crate) fn git_sparse_set(folder: &Path, paths: &[String]) -> Result<(), GitError> {
    in_folder(folder, || GitVcs::default().choose_paths(folder, paths))
}
