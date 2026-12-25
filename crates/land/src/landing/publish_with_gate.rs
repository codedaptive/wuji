use crate::landing::{
    advance_origin, back_out_onto, decide_publish, fetch_origin, finish_publish, push_landing, read_judged_remote,
    read_push_intent, read_resolved_landing_state, LandingState, PublishGate, PublishStep, PushIntentState, PushResult,
    PushStepError, RemoteStand,
};
use crate::squash::read_tip;
use std::ops::ControlFlow;
use std::path::Path;
use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRemote, GitRepo, LogOps};
use wuji_types::{LandRefs, Oid, OpPhase, PublishAnswer, PublishError, PublishOutcome};

#[allow(clippy::too_many_arguments)]
pub(crate) fn publish_with_gate<
    G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory + GitRemote + GitFolder,
    L: ?Sized + LogOps,
    G2: ?Sized + GitRepo + GitRefs + GitObjects + GitFolder,
    L2: LogOps,
    R,
>(
    git: &G,
    log: &L,
    origin: Option<(&G2, &L2)>,
    fs: &dyn FileSystem,
    refs: &LandRefs,
    actor: &str,
    push: bool,
    catch_up: bool,
    gate: impl Fn(PublishGate<'_>) -> Result<ControlFlow<R>, PublishError>,
) -> Result<Result<PublishOutcome, R>, PushStepError> {
    let common = git.common_dir().map_err(PublishError::Git)?;
    let Some(state) = read_resolved_landing_state(git, fs, &common, refs)? else {
        return Ok(Ok(PublishOutcome { answer: PublishAnswer::NothingToPublish, pushed: false }));
    };
    let (expected, new) = (&state.origin_at_start, &state.newest.integration);
    let local = read_tip(git, &format!("refs/heads/{}", refs.origin_branch)).map_err(PublishError::Squash)?;
    let intent = read_push_intent(log, refs, new)?;
    let read = push && local == *expected;
    let (remote, stand) = if read { read_judged_remote(git, log, origin, refs, &state)? } else { (None, None) };
    let step = decide_publish(push, &intent, remote.as_ref(), &local, Some(&state), stand.as_ref(), catch_up);
    if matches!(step, PublishStep::Push | PublishStep::CatchUp { .. }) || (!push && step == PublishStep::Advance) {
        if let ControlFlow::Break(refusal) = gate(PublishGate::Publish { state: &state })? {
            return Ok(Err(refusal));
        }
    }
    if step != PublishStep::Nothing {
        let paths = crate::attached_checkouts(git, &refs.origin_branch).map_err(PublishError::Git)?;
        if !paths.is_empty() {
            return Err(PublishError::CheckedOut { branch: refs.origin_branch.clone(), paths }.into());
        }
    }
    let origin_moved = || -> Result<Result<PublishAnswer, R>, PublishError> {
        match fetch_origin(git, log, refs, &local, &state.newest.change_id, actor, &gate)? {
            Ok(found) => Ok(Ok(backed_out_onto(git, log, fs, refs, actor, found)?)),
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
            PushResult::Pushed => Ok(Ok(advanced(git, log, fs, &common, refs, &state, actor)?)),
            PushResult::Moved => origin_moved(),
            PushResult::Stood(stand) => stood(&stand),
        }
    };
    let push_at = |lease: Option<&Oid>| push_landing(git, log, origin, fs, refs, &state, actor, lease);
    let answer = match step {
        PublishStep::Nothing => Ok(PublishAnswer::NothingToPublish),
        PublishStep::Push => pushed_to(push_at(Some(expected))?)?,
        PublishStep::CatchUp { found } => pushed_to(push_at(found.as_ref())?)?,
        PublishStep::Advance => Ok(advanced(git, log, fs, &common, refs, &state, actor)?),
        PublishStep::Cleanup => {
            finish_publish(git, log, fs, &common, &state, actor)?;
            Ok(PublishAnswer::Published { origin: new.clone() })
        }
        PublishStep::FetchOrigin => origin_moved()?,
        PublishStep::Stood(stand) => stood(&stand)?,
        PublishStep::BackOut { onto } => Ok(backed_out_onto(git, log, fs, refs, actor, onto)?),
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
    let pushed =
        matches!(answer, PublishAnswer::Published { .. }) && read_push_intent(log, refs, new)? == PushIntentState::Done;
    Ok(Ok(PublishOutcome { answer, pushed }))
}

fn advanced<G: ?Sized + GitRefs, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    common: &Path,
    refs: &LandRefs,
    state: &LandingState,
    actor: &str,
) -> Result<PublishAnswer, PublishError> {
    advance_origin(log, refs, state, actor)?;
    finish_publish(git, log, fs, common, state, actor)?;
    Ok(PublishAnswer::Published { origin: state.newest.integration.clone() })
}

fn backed_out_onto<G: ?Sized + GitRepo + GitRefs + GitHistory, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    refs: &LandRefs,
    actor: &str,
    found: Oid,
) -> Result<PublishAnswer, PublishError> {
    back_out_onto(git, log, fs, refs, actor, Some(&found)).map_err(PublishError::Land)?;
    Ok(PublishAnswer::OriginMoved { found })
}
