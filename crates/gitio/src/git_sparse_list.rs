use crate::in_folder::in_folder;
use ccvcslib::{GitVcs, Vcs};
use std::path::{Path, PathBuf};
use wuji_types::GitError;

pub(crate) fn git_sparse_list(folder: &Path) -> Result<Vec<PathBuf>, GitError> {
    in_folder(folder, || GitVcs::default().partial_paths(folder))
}
