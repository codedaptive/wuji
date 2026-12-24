use crate::landing::{decide_remote_stand, PublishError, RemoteStand};
use crate::squash::{read_tip, LandRefs};
use wuji_api::{GitHistory, GitRefs, GitRemote};
use wuji_types::{FetchRefOutcome, Oid};

pub(crate) fn judge_remote<G: ?Sized + GitRefs + GitRemote + GitHistory>(
    git: &G,
    refs: &LandRefs,
    expected: &Oid,
) -> Result<Option<RemoteStand>, PublishError> {
    let origin_ref = format!("refs/heads/{}", refs.origin_branch);
    let fetched_ref = format!("refs/wuji/fetched/{}", refs.origin_branch);
    let outcome = git.fetch_ref(&refs.remote, &origin_ref, &fetched_ref).map_err(PublishError::Git)?;
    if outcome == FetchRefOutcome::MissingSource {
        return Ok(decide_remote_stand(None, false, false));
    }
    let found = read_tip(git, &fetched_ref).map_err(PublishError::Squash)?;
    let contains = git.is_ancestor(expected, &found).map_err(PublishError::Git)?;
    let behind = !contains && git.is_ancestor(&found, expected).map_err(PublishError::Git)?;
    Ok(decide_remote_stand(Some(found), contains, behind))
}
