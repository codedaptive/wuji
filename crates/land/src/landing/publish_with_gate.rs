//! publish_with_gate: publish's steps, with a gate that may refuse before the landing is published, before a remote
//! someone else moved is taken in, and on a judged remote that stands. It takes no lock: the caller holds `land` and
//! has run recover.
//! No unit test: it runs git, reads the landing state and writes the op log; decide_publish_tests covers its
//! decisions. Covered through publish_judging (by way of publish_with_push_judged and
//! publish_with_push_judged_recorded) by the publish_zit tests in publishing.rs, batch.rs, kills.rs, no_push.rs,
//! repeats.rs, status.rs, evidence.rs, catch_up.rs and recorded.rs, and commit_files_zit's committing.rs and kills.rs.

use crate::landing::{
    advance_origin, back_out_onto, decide_publish, fetch_origin, finish_publish, push_landing, read_judged_remote,
    read_push_intent, read_resolved_landing_state, Judging, LandingState, PublishAnswer, PublishError, PublishGate,
    PublishOutcome, PublishStep, PushIntentState, PushResult, PushStepError, RemoteStand,
};
use crate::squash::{read_tip, LandRefs};
use gitio::{Git, Oid};
use oplog::OpPhase;
use std::ops::ControlFlow;
use std::path::Path;

/// With no landing state: NothingToPublish, the remote not contacted. Otherwise, with expected = the state's
/// origin_at_start and new = its newest member's integration (the state comes resolved from
/// read_resolved_landing_state), the local origin tip decides (decide_publish).
///
/// Push on: the remote is read only when the local origin is at expected (read_judged_remote, which first closes a
/// push intent to new left open by an earlier run, and counts a remote at or past new as at new). Cleanup and BackOut
/// read no remote. Then: push new leased at expected with the batch's evidence refs (push_landing), move the local
/// origin to new, delete each member's squash ref in landing order (finish_publish) and remove the state: Published
/// { origin: new }. One push and one origin move serve the whole batch. A remote already at or past new skips the
/// push; a local origin already at new does only the clean-up. A local origin at neither expected nor new finishes the
/// back-out onto it.
///
/// `judging`: a remote elsewhere (seen before the push, or after it was refused) is judged against expected
/// (judge_remote). One that contains expected is fetched with its evidence refs, the local origin fast-forwarded to
/// it and the landing backed out onto it: OriginMoved { found }. One behind or diverged (absent included) asks the
/// gate Stood; Continue takes it in the same way. With `catch_up` a remote behind is caught up instead: the push
/// leases at its found tip (absent: creating the branch) and goes on as a plain push.
///
/// Push off (SPEC 04 "publish with push off"): no push, no remote intent, the remote is never read and nothing is
/// fetched; only the op log is read for this publish's push intent. While that intent is open (a push-on run killed
/// between its steps): PushIntent { phase: Intent }, nothing changed. Otherwise a local origin at expected moves to
/// new and the clean-up runs: Published { origin: new }; one already at new does only the clean-up: Published; one
/// anywhere else has the landing backed out onto it: OriginMoved { found: the local origin }.
///
/// `gate` is asked Publish before the push or the catch-up, and before step 2 with push off (that run publishes now);
/// never on a push-on Advance (the push already landed), Cleanup or BackOut. It is asked Fetched after a moved remote
/// is fetched and before the local origin moves. Break(refusal) answers Err(refusal) at once: nothing more is pushed
/// or moved, and the landing state stays.
///
/// `pushed` is true only when the answer is Published and this publish's push intent to new, read after the step,
/// closed done, on either setting. The origin never moves backward: every local origin move is protected, the push
/// leased. The push intent's close failing after the push answered is NotRecorded (push_moving); the rest is Publish.
pub(crate) fn publish_with_gate<R>(
    git: &Git,
    refs: &LandRefs,
    actor: &str,
    push: bool,
    judging: Judging,
    gate: impl Fn(PublishGate<'_>) -> Result<ControlFlow<R>, PublishError>,
) -> Result<Result<PublishOutcome, R>, PushStepError> {
    let common = git.common_dir().map_err(PublishError::Git)?;
    let Some(state) = read_resolved_landing_state(git, &common, refs)? else {
        return Ok(Ok(PublishOutcome { answer: PublishAnswer::NothingToPublish, pushed: false }));
    };
    let (expected, new) = (&state.origin_at_start, &state.newest.integration);
    let local = read_tip(git, &format!("refs/heads/{}", refs.origin_branch)).map_err(PublishError::Squash)?;
    let intent = read_push_intent(&common, refs, new)?;
    let read = push && local == *expected;
    let (remote, stand) = if read { read_judged_remote(git, &common, refs, &state, judging)? } else { (None, None) };
    let catch_up = judging == Judging::On { catch_up: true };
    let step = decide_publish(push, &intent, remote.as_ref(), &local, Some(&state), stand.as_ref(), catch_up);
    if matches!(step, PublishStep::Push | PublishStep::CatchUp { .. }) || (!push && step == PublishStep::Advance) {
        if let ControlFlow::Break(refusal) = gate(PublishGate::Publish { state: &state })? {
            return Ok(Err(refusal));
        }
    }
    let origin_moved = || -> Result<Result<PublishAnswer, R>, PublishError> {
        match fetch_origin(git, &common, refs, &local, &state.newest.change_id, actor, &gate)? {
            Ok(found) => Ok(Ok(backed_out_onto(git, refs, actor, found)?)),
            Err(refusal) => Ok(Err(refusal)),
        }
    };
    let stood = |stand: &RemoteStand| -> Result<Result<PublishAnswer, R>, PublishError> {
        match gate(PublishGate::Stood { stand, expected })? {
            ControlFlow::Break(refusal) => Ok(Err(refusal)),
            ControlFlow::Continue(()) => origin_moved(),
        }
    };
    let pushed_to = |result: PushResult| -> Result<Result<PublishAnswer, R>, PublishError> {
        match result {
            PushResult::Pushed => Ok(Ok(advanced(git, &common, refs, &state, actor)?)),
            PushResult::Moved => origin_moved(),
            PushResult::Stood(stand) => stood(&stand),
        }
    };
    let answer = match step {
        PublishStep::Nothing => Ok(PublishAnswer::NothingToPublish),
        PublishStep::Push => pushed_to(push_landing(git, &common, refs, &state, actor, Some(expected))?)?,
        PublishStep::CatchUp { found } => pushed_to(push_landing(git, &common, refs, &state, actor, found.as_ref())?)?,
        PublishStep::Advance => Ok(advanced(git, &common, refs, &state, actor)?),
        PublishStep::Cleanup => {
            finish_publish(git, &common, &state, actor)?;
            Ok(PublishAnswer::Published { origin: new.clone() })
        }
        PublishStep::FetchOrigin => origin_moved()?,
        PublishStep::Stood(stand) => stood(&stand)?,
        PublishStep::BackOut { onto } => Ok(backed_out_onto(git, refs, actor, onto)?),
        PublishStep::RemoteMissing => {
            let refname = format!("refs/heads/{}", refs.origin_branch);
            return Err(PublishError::RemoteMissing { remote: refs.remote.clone(), refname }.into());
        }
        PublishStep::PushOpen { op_id } => {
            return Err(PublishError::PushIntent { op_id, phase: OpPhase::Intent }.into())
        }
    };
    let answer = match answer {
        Ok(answer) => answer,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let pushed = matches!(answer, PublishAnswer::Published { .. })
        && read_push_intent(&common, refs, new)? == PushIntentState::Done;
    Ok(Ok(PublishOutcome { answer, pushed }))
}

/// Step 2 moves the local origin from expected to new, then the clean-up: Published { origin: new }. Push on, the
/// remote is at or past new; push off, the remote is not consulted.
fn advanced(
    git: &Git,
    common: &Path,
    refs: &LandRefs,
    state: &LandingState,
    actor: &str,
) -> Result<PublishAnswer, PublishError> {
    advance_origin(git, common, refs, state, actor)?;
    finish_publish(git, common, state, actor)?;
    Ok(PublishAnswer::Published { origin: state.newest.integration.clone() })
}

/// Integration put on the local origin tip `found` and the landing state removed: OriginMoved { found }.
fn backed_out_onto(git: &Git, refs: &LandRefs, actor: &str, found: Oid) -> Result<PublishAnswer, PublishError> {
    back_out_onto(git, refs, actor, Some(&found)).map_err(PublishError::Land)?;
    Ok(PublishAnswer::OriginMoved { found })
}
