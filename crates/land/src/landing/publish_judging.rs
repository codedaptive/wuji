use crate::landing::{
    advance_origin, back_out_onto, decide_publish, fetch_origin, finish_publish, push_landing, read_judged_remote,
    read_push_intent, read_resolved_landing_state, LandingState, PublishStep, PushIntentState, PushResult,
    PushStepError, RemoteStand,
};
use crate::squash::read_tip;
use std::path::Path;
use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRemote, GitRepo, LogOps};
use wuji_types::{LandRefs, Oid, OpPhase, PublishError, PublishJudged};

#[allow(clippy::too_many_arguments)]
pub(crate) fn publish_judging<
    G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory + GitRemote + GitFolder,
    L: ?Sized + LogOps,
    G2: ?Sized + GitRepo + GitRefs + GitObjects + GitFolder,
    L2: LogOps,
>(
    git: &G,
    log: &L,
    origin: Option<(&G2, &L2)>,
    fs: &dyn FileSystem,
    refs: &LandRefs,
    actor: &str,
    push: bool,
    catch_up: bool,
) -> Result<PublishJudged, PushStepError> {
    let common = git.common_dir().map_err(PublishError::Git)?;
    let Some(state) = read_resolved_landing_state(git, fs, &common, refs)? else {
        return Ok(PublishJudged::NothingToPublish);
    };
    let expected = &state.origin_at_start;
    let local = read_tip(git, &format!("refs/heads/{}", refs.origin_branch)).map_err(PublishError::Squash)?;
    let intent = read_push_intent(log, refs, &state.newest.integration)?;
    let (remote, stand) = if push && local == *expected {
        read_judged_remote(git, log, origin, refs, &state)?
    } else {
        (None, None)
    };
    let step = decide_publish(push, &intent, remote.as_ref(), &local, Some(&state), stand.as_ref(), catch_up);
    if step != PublishStep::Nothing {
        crate::checkout::refuse_checked_out(git, &refs.origin_branch)?;
    }
    let back_out = |found| backed_out_onto(git, log, fs, refs, actor, found);
    let origin_moved = || back_out(fetch_origin(git, log, refs, &local, &state.newest.change_id, actor)?);
    let finish = |advance| {
        if advance {
            advance_origin(log, refs, &state, actor)?;
        }
        advanced(git, log, fs, &common, refs, &state, actor)
    };
    let push_at = |lease: Option<&Oid>| push_landing(git, log, origin, refs, &state, actor, lease);
    publish_decided(step, refs, expected, push_at, finish, origin_moved, back_out)
}

fn publish_decided(
    step: PublishStep,
    refs: &LandRefs,
    expected: &Oid,
    push_at: impl FnOnce(Option<&Oid>) -> Result<PushResult, PushStepError>,
    finish: impl FnOnce(bool) -> Result<PublishJudged, PublishError>,
    origin_moved: impl FnOnce() -> Result<PublishJudged, PublishError>,
    back_out: impl FnOnce(Oid) -> Result<PublishJudged, PublishError>,
) -> Result<PublishJudged, PushStepError> {
    let result = match step {
        PublishStep::Nothing => return Ok(PublishJudged::NothingToPublish),
        PublishStep::Push => push_at(Some(expected))?,
        PublishStep::CatchUp { found } => push_at(found.as_ref())?,
        PublishStep::Advance | PublishStep::Cleanup => return Ok(finish(step == PublishStep::Advance)?),
        PublishStep::FetchOrigin => PushResult::Moved,
        PublishStep::Stood(stand) => PushResult::Stood(stand),
        PublishStep::BackOut { onto } => return Ok(back_out(onto)?),
        PublishStep::RemoteMissing => {
            let refname = format!("refs/heads/{}", refs.origin_branch);
            return Err(PublishError::RemoteMissing { remote: refs.remote.clone(), refname }.into());
        }
        PublishStep::PushOpen { op_id } => {
            return Err(PublishError::PushIntent { op_id, phase: OpPhase::Intent }.into())
        }
    };
    Ok(pushed_judged(result, expected, || finish(true), origin_moved)?)
}

fn pushed_judged(
    result: PushResult,
    expected: &Oid,
    advance: impl FnOnce() -> Result<PublishJudged, PublishError>,
    origin_moved: impl FnOnce() -> Result<PublishJudged, PublishError>,
) -> Result<PublishJudged, PublishError> {
    match result {
        PushResult::Pushed => advance(),
        PushResult::Moved => origin_moved(),
        PushResult::Stood(RemoteStand::Behind { found }) => {
            Ok(PublishJudged::RemoteBehind { found, expected: expected.clone() })
        }
        PushResult::Stood(RemoteStand::Diverged { found }) => {
            Ok(PublishJudged::RemoteDiverged { found, expected: expected.clone() })
        }
    }
}

fn advanced<G: ?Sized + GitRefs, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    common: &Path,
    refs: &LandRefs,
    state: &LandingState,
    actor: &str,
) -> Result<PublishJudged, PublishError> {
    finish_publish(git, log, fs, common, state, actor)?;
    let origin = &state.newest.integration;
    let pushed = read_push_intent(log, refs, origin)? == PushIntentState::Done;
    Ok(PublishJudged::Published { origin: origin.clone(), pushed })
}

fn backed_out_onto<G: ?Sized + GitRepo + GitRefs + GitHistory, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    refs: &LandRefs,
    actor: &str,
    found: Oid,
) -> Result<PublishJudged, PublishError> {
    back_out_onto(git, log, fs, refs, actor, Some(&found)).map_err(PublishError::Land)?;
    Ok(PublishJudged::OriginMoved { found })
}
