use crate::landing::{fetch_evidence, integration_op, landing_applied, PublishError, PublishGate};
use crate::squash::{read_tip, LandRefs};
use std::ops::ControlFlow;
use wuji_api::{GitRefs, GitRemote, LogOps};
use wuji_types::{ChangeId, FetchRefOutcome, Oid, ProtectedRef};

pub(crate) fn fetch_origin<G: ?Sized + GitRefs + GitRemote, L: ?Sized + LogOps, R>(
    git: &G,
    log: &L,
    refs: &LandRefs,
    local: &Oid,
    change_id: &ChangeId,
    actor: &str,
    gate: &impl Fn(PublishGate<'_>) -> Result<ControlFlow<R>, PublishError>,
) -> Result<Result<Oid, R>, PublishError> {
    let origin_ref = format!("refs/heads/{}", refs.origin_branch);
    let fetched_ref = format!("refs/wuji/fetched/{}", refs.origin_branch);
    let outcome = git.fetch_ref(&refs.remote, &origin_ref, &fetched_ref).map_err(PublishError::Git)?;
    if outcome == FetchRefOutcome::MissingSource {
        return Err(PublishError::RemoteMissing { remote: refs.remote.clone(), refname: origin_ref });
    }
    let found = read_tip(git, &fetched_ref).map_err(PublishError::Squash)?;
    fetch_evidence(git, log, refs, &found, change_id, actor)?;
    if let ControlFlow::Break(refusal) = gate(PublishGate::Fetched { found: &found })? {
        return Ok(Err(refusal));
    }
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
    Ok(Ok(found))
}
