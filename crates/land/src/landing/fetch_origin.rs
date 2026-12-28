use crate::landing::{integration_op, landing_applied};
use crate::squash::read_tip;
use wuji_api::{GitRefs, GitRemote, LogOps};
use wuji_types::{ChangeId, FetchRefOutcome, LandRefs, Oid, ProtectedRef, PublishError};

pub(crate) fn fetch_origin<G: ?Sized + GitRefs + GitRemote, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    refs: &LandRefs,
    local: &Oid,
    change_id: &ChangeId,
    actor: &str,
) -> Result<Oid, PublishError> {
    let origin_ref = format!("refs/heads/{}", refs.origin_branch);
    let fetched_ref = format!("refs/wuji/fetched/{}", refs.origin_branch);
    let outcome = git.fetch_ref(&refs.remote, &origin_ref, &fetched_ref).map_err(PublishError::Git)?;
    if outcome == FetchRefOutcome::MissingSource {
        return Err(PublishError::RemoteMissing { remote: refs.remote.clone(), refname: origin_ref });
    }
    let found = read_tip(git, &fetched_ref).map_err(PublishError::Squash)?;
    let op = integration_op(
        "publish-fetched",
        &origin_ref,
        local,
        &found,
        change_id,
        log.new_op_id(),
        actor,
        log.unix_now(),
    );
    let protected = [ProtectedRef { refname: origin_ref, by: "publish".to_string() }];
    landing_applied(log.apply_protected(&op, &protected)).map_err(PublishError::Land)?;
    Ok(found)
}
