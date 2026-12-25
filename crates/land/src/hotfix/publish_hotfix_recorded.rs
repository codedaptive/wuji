use crate::evidence::{evidence_for, missing_names};
use crate::hotfix::{
    apply_hotfix_op, decide_hotfix, hotfix_change_id, hotfix_op, integration_follows, judged_remote_step, HotfixRun,
    HotfixStep,
};
use crate::landing::{read_landing_state, read_push_intent, PushIntentState, PushStepError};
use crate::squash::read_tip;
use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRemote, GitRepo, LogOps};
use wuji_types::{
    CheckedPublish, EvidenceRule, HotfixJudged, HotfixOutcome, HotfixRule, LandRefs, Oid, OpPhase, PublishError,
    PublishRecordedError,
};

const KIND: &str = "publish-hotfix";

#[allow(clippy::too_many_arguments)]
pub fn publish_hotfix_recorded<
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
    rule: Option<&EvidenceRule>,
    hotfix_rule: Option<&HotfixRule>,
    hotfix: &Oid,
) -> Result<HotfixJudged, PublishRecordedError> {
    publish(git, log, origin, fs, refs, actor, push, catch_up, rule.zip(hotfix_rule), hotfix)
        .map_err(PublishRecordedError::from)
}

#[allow(clippy::too_many_arguments)]
fn publish<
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
    rules: Option<(&EvidenceRule, &HotfixRule)>,
    hotfix: &Oid,
) -> Result<HotfixJudged, PushStepError> {
    let Some((rule, hotfix_rule)) = rules else {
        return Ok(HotfixJudged::Checked(CheckedPublish::NoRule));
    };
    let common = git.common_dir().map_err(PublishError::Git)?;
    let origin_tip = read_tip(git, &format!("refs/heads/{}", refs.origin_branch)).map_err(PublishError::Squash)?;
    let info = git.commit_info(hotfix).map_err(PublishError::Git)?;
    let integration = read_tip(git, &format!("refs/heads/{}", refs.integration_branch)).map_err(PublishError::Squash)?;
    let landing = read_landing_state(fs, &common).map_err(PublishError::State)?.is_some();
    let hotfix_names = hotfix_rule.names.as_slice();
    let lacked = |names: &[String]| {
        evidence_for(git, hotfix).map(|entries| missing_names(names, &entries)).map_err(PublishError::Git)
    };
    let checked = HotfixJudged::Checked;
    let repeat = match decide_hotfix(&origin_tip, hotfix, &info.parents, hotfix_names, lacked)? {
        HotfixStep::Publish => false,
        HotfixStep::Repeat => true,
        HotfixStep::NotOnOrigin => {
            let outcome = HotfixOutcome::NotOnOrigin { parents: info.parents, origin: origin_tip };
            return Ok(checked(CheckedPublish::Done(outcome)));
        }
        HotfixStep::EvidenceMissing { names } => {
            return Ok(checked(CheckedPublish::EvidenceMissing { commit: hotfix.clone(), names }))
        }
    };
    let paths = crate::attached_checkouts(git, &refs.origin_branch).map_err(PublishError::Git)?;
    if !paths.is_empty() {
        return Err(PublishError::CheckedOut { branch: refs.origin_branch.clone(), paths }.into());
    }
    if repeat {
        return Ok(checked(repeated(log, refs, hotfix, &info.parents, &integration)?));
    }
    let change_id = hotfix_change_id(git, log, &info.message)?;
    let follows = integration_follows(landing, &integration, &origin_tip);
    let run = HotfixRun {
        git,
        log,
        origin,
        fs,
        refs,
        actor,
        origin_tip: &origin_tip,
        hotfix,
        follows,
        change_id: &change_id,
    };
    if push {
        if let Some(answer) = judged_remote_step(&run, rule, hotfix_names, catch_up)? {
            return Ok(answer);
        }
    } else if let PushIntentState::Open { op_id } = read_push_intent(log, refs, hotfix)? {
        return Err(PublishError::PushIntent { op_id, phase: OpPhase::Intent }.into());
    }
    let op = hotfix_op(KIND, refs, &origin_tip, hotfix, follows, &change_id, log.new_op_id(), actor, log.unix_now());
    apply_hotfix_op(&run, &op)?;
    let pushed = read_push_intent(log, refs, hotfix)? == PushIntentState::Done;
    let published = HotfixOutcome::Published { origin: hotfix.clone(), integration_followed: follows, pushed };
    Ok(HotfixJudged::Checked(CheckedPublish::Done(published)))
}

fn repeated<L: ?Sized + LogOps>(
    log: &L,
    refs: &LandRefs,
    hotfix: &Oid,
    parents: &[Oid],
    integration: &Oid,
) -> Result<CheckedPublish<HotfixOutcome>, PublishError> {
    let pushed = match parents {
        [_] => read_push_intent(log, refs, hotfix)? == PushIntentState::Done,
        _ => false,
    };
    let integration_followed = integration == hotfix;
    Ok(CheckedPublish::Done(HotfixOutcome::Published { origin: hotfix.clone(), integration_followed, pushed }))
}
