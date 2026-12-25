use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::path_from_repo::path_from_repo;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;
use wuji_types::GitError;

pub(crate) fn git_worktree_remove(git: &Git, path: &Path, force: bool) -> Result<(), GitError> {
    let target = if path.as_os_str().is_empty() { path.to_path_buf() } else { path_from_repo(&git.repo, path) };
    GitVcs::default().remove_working_copy(&git.repo, &target, force).map_err(git_error_from_vcs_error)
}
