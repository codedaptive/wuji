use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::windows_form::windows_form;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use std::path::PathBuf;
use wuji_types::GitError;

pub(crate) fn git_hooks_path(git: &Git) -> Result<PathBuf, GitError> {
    Ok(windows_form(GitVcs::default().hooks_folder(&git.repo).map_err(git_error_from_vcs_error)?.folder))
}
