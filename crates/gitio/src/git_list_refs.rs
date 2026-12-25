use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::ref_list_from_values::ref_list_from_values;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_types::{GitError, Oid};

pub(crate) fn git_list_refs(git: &Git, prefix: &str) -> Result<Vec<(Oid, String)>, GitError> {
    ref_list_from_values(GitVcs::default().refs_under(&git.repo, prefix).map_err(git_error_from_vcs_error)?)
}
