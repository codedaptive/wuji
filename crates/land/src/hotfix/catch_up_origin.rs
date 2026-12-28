use crate::hotfix::{apply_hotfix_op, hotfix_op, HotfixRun};
use crate::squash::read_tip;
use wuji_api::{GitRefs, GitRemote, LogOps};
use wuji_types::{FetchRefOutcome, HotfixJudged, PublishError};

const KIND: &str = "publish-hotfix-fetched";

pub(crate) fn catch_up_origin<G: ?Sized + GitRefs + GitRemote, L: ?Sized + LogOps, G2: ?Sized, L2>(
    run: &HotfixRun<'_, G, L, G2, L2>,
) -> Result<HotfixJudged, PublishError> {
    let origin_ref = format!("refs/heads/{}", run.refs.origin_branch);
    let fetched_ref = format!("refs/wuji/fetched/{}", run.refs.origin_branch);
    let outcome = run.git.fetch_ref(&run.refs.remote, &origin_ref, &fetched_ref).map_err(PublishError::Git)?;
    if outcome == FetchRefOutcome::MissingSource {
        return Err(PublishError::RemoteMissing { remote: run.refs.remote.clone(), refname: origin_ref });
    }
    let found = read_tip(run.git, &fetched_ref).map_err(PublishError::Squash)?;
    let (op_id, at) = (run.log.new_op_id(), run.log.unix_now());
    let op = hotfix_op(KIND, run.refs, run.origin_tip, &found, run.follows, run.change_id, op_id, run.actor, at);
    apply_hotfix_op(run, &op)?;
    Ok(HotfixJudged::OriginMoved { found })
}
