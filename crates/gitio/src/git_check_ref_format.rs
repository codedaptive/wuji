use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_types::GitError;

pub(crate) fn git_check_ref_format(git: &Git, refname: &str) -> Result<bool, GitError> {
    GitVcs::default().is_valid_ref_name(&git.repo, refname).map_err(git_error_from_vcs_error)
}
