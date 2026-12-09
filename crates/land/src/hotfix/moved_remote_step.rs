//! moved_remote_step: publish_hotfix_checked's step 1, which takes in any remote it does not push to (SPEC-land 11,
//! "Step 1").
//! No unit test: it reads and pushes to the remote and writes the op log. Covered by tests/hotfix_zit:
//! moved_remote.rs (both cases), publishing.rs hotfix_pushes_evidence_and_moves_both_branches_in_one_op, intents.rs
//! (an open intent closed failed then pushed, closed done with no second push) and kills.rs
//! killed_between_push_and_local_move_recovers_once.

use crate::evidence::EvidenceRule;
use crate::hotfix::{catch_up_origin, HotfixOutcome, HotfixRun};
use crate::landing::{
    evidence_pushes, push_landed, push_moving, remote_origin, settle_push_intent, CheckedPublish, PublishError,
    PushResult, PushStepError,
};

/// Step 1. The remote's origin is read and whether the hotfix already landed there (push_landed: at or past H); a
/// push intent an earlier run left open for O to H is closed from it first (settle_push_intent). Landed: None, go
/// on. No origin branch on the remote: RemoteMissing. At O: H pushed leased at O with the hotfix's evidence refs
/// (evidence_pushes, push_moving); Pushed is None. Anywhere else, or the push finding the remote moved:
/// Some(catch_up_origin's answer).
pub(crate) fn moved_remote_step(
    run: &HotfixRun<'_>,
    rule: &EvidenceRule,
    hotfix_names: &[String],
) -> Result<Option<CheckedPublish<HotfixOutcome>>, PushStepError> {
    let remote = remote_origin(run.git, run.refs)?;
    let landed = push_landed(run.git, run.refs, remote.as_ref(), run.origin, run.hotfix)?;
    settle_push_intent(run.common, run.refs, run.hotfix, remote.as_ref(), landed)?;
    let result = match remote {
        _ if landed => PushResult::Pushed,
        None => {
            return Err(PublishError::RemoteMissing {
                remote: run.refs.remote.clone(),
                refname: format!("refs/heads/{}", run.refs.origin_branch),
            }
            .into())
        }
        Some(at) if at == *run.origin => {
            let evidence = evidence_pushes(run.git, [run.hotfix]).map_err(PublishError::Git)?;
            let (git, common, refs, origin) = (run.git, run.common, run.refs, run.origin);
            push_moving(git, common, refs, origin, Some(origin), false, run.hotfix, run.change_id, evidence, run.actor)?
        }
        Some(_) => PushResult::Moved,
    };
    Ok(match result {
        PushResult::Pushed => None,
        // push_moving does not judge here (judge false), so it never answers Stood.
        PushResult::Moved | PushResult::Stood(_) => Some(catch_up_origin(run, rule, hotfix_names)?),
    })
}
