use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_types::GitError;

pub(crate) fn git_remote_push_urls(git: &Git, remote: &str) -> Result<Vec<String>, GitError> {
    GitVcs::default().remote_push_urls(&git.repo, remote).map_err(git_error_from_vcs_error)
}
