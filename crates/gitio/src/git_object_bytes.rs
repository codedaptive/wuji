use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_types::{GitError, Oid};

pub(crate) fn git_object_bytes(git: &Git, ids: &[Oid]) -> Result<Vec<Vec<u8>>, GitError> {
    let texts: Vec<String> = ids.iter().map(|id| id.as_str().to_string()).collect();
    GitVcs::default().stored_contents(&git.repo, &texts).map_err(git_error_from_vcs_error)
}
