use crate::landing::PublishError;
use crate::squash::{read_tip, LandRefs};
use wuji_api::{GitHistory, GitRefs, GitRemote};
use wuji_types::{FetchRefOutcome, Oid};

pub(crate) fn push_landed<G: ?Sized + GitRefs + GitRemote + GitHistory>(
    git: &G,
    refs: &LandRefs,
    remote: Option<&Oid>,
    expected: &Oid,
    new: &Oid,
) -> Result<bool, PublishError> {
    match remote {
        Some(remote) if remote == new => return Ok(true),
        None => return Ok(false),
        Some(remote) if remote == expected => return Ok(false),
        Some(_) => {}
    }
    let origin_ref = format!("refs/heads/{}", refs.origin_branch);
    let fetched_ref = format!("refs/wuji/fetched/{}", refs.origin_branch);
    let outcome = git.fetch_ref(&refs.remote, &origin_ref, &fetched_ref).map_err(PublishError::Git)?;
    if outcome == FetchRefOutcome::MissingSource {
        return Ok(false);
    }
    let fetched = read_tip(git, &fetched_ref).map_err(PublishError::Squash)?;
    git.is_ancestor(new, &fetched).map_err(PublishError::Git)
}
