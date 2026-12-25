use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_types::GitError;

pub(crate) fn git_maintenance(git: &Git) -> Result<(), GitError> {
    GitVcs::default().pack_store(&git.repo).map_err(git_error_from_vcs_error)
}
