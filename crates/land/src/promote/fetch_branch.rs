use super::PromoteError;
use gitio::{FetchRefOutcome, Git, Oid};

pub(super) fn fetch_branch(git: &Git, remote: &str, branch: &str) -> Result<Option<Oid>, PromoteError> {
    let refname = format!("refs/heads/{branch}");
    let fetched = format!("refs/wuji/fetched/{branch}");
    if git.fetch_ref(remote, &refname, &fetched).map_err(PromoteError::Git)? == FetchRefOutcome::MissingSource {
        return Ok(None);
    }
    git.read_ref(&fetched).map_err(PromoteError::Git)
}
