use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::fetch_ref_outcome_from_fetch::fetch_ref_outcome_from_fetch;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_types::{FetchRefOutcome, GitError};

pub(crate) fn git_fetch_ref(git: &Git, remote: &str, src: &str, dst: &str) -> Result<FetchRefOutcome, GitError> {
    Ok(fetch_ref_outcome_from_fetch(
        GitVcs::default()
            .fetch_ref(&git.repo, remote, src, dst)
            .map_err(git_error_from_vcs_error)?))
}
