use crate::hotfix::{
    apply_hotfix_op, decide_hotfix, hotfix_change_id, hotfix_op, integration_follows, judged_remote_step, HotfixRun,
    HotfixStep,
};
use crate::landing::{read_landing_state, read_push_intent, PushIntentState, PushStepError};
use crate::squash::read_tip;
use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRemote, GitRepo, LogOps};
use wuji_types::{HotfixJudged, LandRefs, Oid, OpPhase, PublishError, PublishRecordedError};

const KIND: &str = "publish-hotfix";

#[allow(clippy::too_many_arguments)]
pub fn publish_hotfix_recorded<
    G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory + GitRemote + GitFolder,
    L: ?Sized + LogOps,
    G2: ?Sized + GitRefs + GitFolder,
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
    hotfix: &Oid,
) -> Result<HotfixJudged, PublishRecordedError> {
    publish(git, log, origin, fs, refs, actor, push, catch_up, hotfix).map_err(PublishRecordedError::from)
}

#[allow(clippy::too_many_arguments)]
fn publish<
    G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory + GitRemote + GitFolder,
    L: ?Sized + LogOps,
    G2: ?Sized + GitRefs + GitFolder,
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
    hotfix: &Oid,
) -> Result<HotfixJudged, PushStepError> {
    let common = git.common_dir().map_err(PublishError::Git)?;
    let origin_tip = read_tip(git, &format!("refs/heads/{}", refs.origin_branch)).map_err(PublishError::Squash)?;
    let info = git.commit_info(hotfix).map_err(PublishError::Git)?;
    let integration = read_tip(git, &format!("refs/heads/{}", refs.integration_branch)).map_err(PublishError::Squash)?;
    let landing = read_landing_state(fs, &common).map_err(PublishError::State)?.is_some();
    let repeat = match decide_hotfix(&origin_tip, hotfix, &info.parents) {
        HotfixStep::Publish => false,
        HotfixStep::Repeat => true,
        HotfixStep::NotOnOrigin => {
            return Ok(HotfixJudged::NotOnOrigin { parents: info.parents, origin: origin_tip });
        }
    };
    crate::checkout::refuse_checked_out(git, &refs.origin_branch)?;
    if repeat {
        return repeated(log, refs, hotfix, &info.parents, &integration).map_err(PushStepError::from);
    }
    let change_id = hotfix_change_id(git, log, &info.message)?;
    let follows = integration_follows(landing, &integration, &origin_tip);
    let run = HotfixRun {
        git,
        log,
        origin,
        refs,
        actor,
        origin_tip: &origin_tip,
        hotfix,
        follows,
        change_id: &change_id,
    };
    if push {
        if let Some(answer) = judged_remote_step(&run, catch_up)? {
            return Ok(answer);
        }
    } else if let PushIntentState::Open { op_id } = read_push_intent(log, refs, hotfix)? {
        return Err(PublishError::PushIntent { op_id, phase: OpPhase::Intent }.into());
    }
    let op = hotfix_op(KIND, refs, &origin_tip, hotfix, follows, &change_id, log.new_op_id(), actor, log.unix_now());
    apply_hotfix_op(&run, &op)?;
    let pushed = read_push_intent(log, refs, hotfix)? == PushIntentState::Done;
    Ok(HotfixJudged::Published { origin: hotfix.clone(), integration_followed: follows, pushed })
}

fn repeated<L: ?Sized + LogOps>(
    log: &L,
    refs: &LandRefs,
    hotfix: &Oid,
    parents: &[Oid],
    integration: &Oid,
) -> Result<HotfixJudged, PublishError> {
    let pushed = match parents {
        [_] => read_push_intent(log, refs, hotfix)? == PushIntentState::Done,
        _ => false,
    };
    let integration_followed = integration == hotfix;
    Ok(HotfixJudged::Published { origin: hotfix.clone(), integration_followed, pushed })
}
