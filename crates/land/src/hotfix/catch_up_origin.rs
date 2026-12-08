//! catch_up_origin: a hotfix finding the remote's origin branch moved by someone else takes it in without backing
//! anything out (SPEC-land 11, "Step 1": OriginMoved).
//! No unit test: it fetches from the remote, reads evidence and moves refs through the op log; fetched_gap_tests
//! covers its refusal. Covered by tests/hotfix_zit: moved_remote.rs evidenced_remote_is_taken_in_without_backing_out
//! (F and its record taken in, one publish-hotfix-fetched op, the landing in flight untouched) and
//! unevidenced_remote_is_not_taken_in (OriginUnevidenced, the local origin unmoved).

use crate::evidence::{evidence_for, missing_names, EvidenceRule};
use crate::hotfix::{apply_hotfix_op, fetched_gap, hotfix_op, HotfixOutcome, HotfixRun};
use crate::landing::{fetch_evidence, CheckedPublish, PublishError};
use crate::squash::read_tip;
use gitio::FetchRefOutcome;
use oplog::{new_op_id, unix_now};

/// The catch-up op's kind.
const KIND: &str = "publish-hotfix-fetched";

/// Fetches the remote's `refs/heads/<origin_branch>` onto `refs/wuji/fetched/<origin_branch>` (RemoteMissing when
/// the remote has none) and reads it as F, then brings F's evidence records home (fetch_evidence, one
/// evidence-fetched op each). F not holding an item of the rule's `publish` list and not holding one of `hotfix_names` (the
/// hotfix rule's; fetched_gap) is OriginUnevidenced { found: F, names: the `publish` items it does not hold }, nothing
/// moved.
/// Otherwise one `publish-hotfix-fetched` op (hotfix_op, apply_hotfix_op) moves the local origin from O to F, and
/// integration with it when it follows: Done(OriginMoved { found: F }). The landing state and every squash ref are
/// left as they are.
pub(crate) fn catch_up_origin(
    run: &HotfixRun<'_>,
    rule: &EvidenceRule,
    hotfix_names: &[String],
) -> Result<CheckedPublish<HotfixOutcome>, PublishError> {
    let origin_ref = format!("refs/heads/{}", run.refs.origin_branch);
    let fetched_ref = format!("refs/wuji/fetched/{}", run.refs.origin_branch);
    let outcome = run.git.fetch_ref(&run.refs.remote, &origin_ref, &fetched_ref).map_err(PublishError::Git)?;
    if outcome == FetchRefOutcome::MissingSource {
        return Err(PublishError::RemoteMissing { remote: run.refs.remote.clone(), refname: origin_ref });
    }
    let found = read_tip(run.git, &fetched_ref).map_err(PublishError::Squash)?;
    fetch_evidence(run.git, run.common, run.refs, &found, run.change_id, run.actor)?;
    let entries = evidence_for(run.git, &found).map_err(PublishError::Git)?;
    let hotfix_lacked = missing_names(hotfix_names, &entries);
    if let Some(names) = fetched_gap(missing_names(&rule.publish, &entries), &hotfix_lacked) {
        return Ok(CheckedPublish::OriginUnevidenced { found, names });
    }
    let (op_id, at) = (new_op_id(), unix_now());
    let op = hotfix_op(KIND, run.refs, run.origin, &found, run.follows, run.change_id, op_id, run.actor, at);
    apply_hotfix_op(run, &op)?;
    Ok(CheckedPublish::Done(HotfixOutcome::OriginMoved { found }))
}
