use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_types::GitError;

pub(crate) fn git_trailers(git: &Git, message: &str) -> Result<Vec<(String, String)>, GitError> {
    GitVcs::default().message_trailers(&git.repo, message).map_err(git_error_from_vcs_error)
}
