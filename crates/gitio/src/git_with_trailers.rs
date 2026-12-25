use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_types::GitError;

pub(crate) fn git_with_trailers(git: &Git, message: &str, trailers: &[(String, String)]) -> Result<String, GitError> {
    GitVcs::default().message_with_trailers(&git.repo, message, trailers).map_err(git_error_from_vcs_error)
}
