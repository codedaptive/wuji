use crate::in_folder::in_folder;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;
use wuji_types::GitError;

pub(crate) fn git_worktree_fill(folder: &Path) -> Result<(), GitError> {
    in_folder(folder, || GitVcs::default().fill_working_copy(folder))
}
