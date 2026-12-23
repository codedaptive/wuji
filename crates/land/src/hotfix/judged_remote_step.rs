use crate::evidence::EvidenceRule;
use crate::hotfix::{catch_up_origin, decide_hotfix_remote, judge_push_answer, HotfixJudged, HotfixRemote, HotfixRun};
use crate::landing::{
    evidence_pushes, judge_remote, push_landed, remote_origin, settle_push_intent, PublishError, PushResult,
    PushStepError, RemoteStand,
};
use crate::origin::{push_origin, IncomingLayout, OriginPush};
use gitio::Oid;

fn push(run: &HotfixRun<'_>, lease: Option<&Oid>) -> Result<PushResult, PushStepError> {
    let evidence = evidence_pushes(run.git, [run.hotfix]).map_err(PublishError::Git)?;
    let push = OriginPush {
        git: run.git,
        common: run.common,
        refs: run.refs,
        actor: run.actor,
        change_id: run.change_id,
        expected: run.origin,
        new: run.hotfix,
        verb: "publish-hotfix",
        layout: IncomingLayout::Named,
    };
    push_origin(&push, lease, evidence)
}

pub(crate) fn judged_remote_step(
    run: &HotfixRun<'_>,
    rule: &EvidenceRule,
    hotfix_names: &[String],
    catch_up: bool,
) -> Result<Option<HotfixJudged>, PushStepError> {
    let remote = remote_origin(run.git, run.refs)?;
    let landed = push_landed(run.git, run.refs, remote.as_ref(), run.origin, run.hotfix)?;
    settle_push_intent(run.common, run.refs, run.hotfix, remote.as_ref(), landed)?;
    let stand = match !landed && remote.as_ref() != Some(run.origin) {
        true => judge_remote(run.git, run.refs, run.origin)?,
        false => None,
    };
    let result = match decide_hotfix_remote(landed, remote.as_ref(), run.origin, stand.as_ref(), catch_up) {
        HotfixRemote::Landed => PushResult::Pushed,
        HotfixRemote::Push { lease } => match judge_push_answer(push(run, lease.as_ref()))? {
            Ok(result) => result,
            Err(judged) => return Ok(Some(judged)),
        },
        HotfixRemote::TakeIn => PushResult::Moved,
        HotfixRemote::Stood(stand) => PushResult::Stood(stand),
    };
    let expected = run.origin.clone();
    Ok(match result {
        PushResult::Pushed => None,
        PushResult::Moved => Some(HotfixJudged::Checked(catch_up_origin(run, rule, hotfix_names)?)),
        PushResult::Stood(RemoteStand::Behind { found }) => Some(HotfixJudged::RemoteBehind { found, expected }),
        PushResult::Stood(RemoteStand::Diverged { found }) => Some(HotfixJudged::RemoteDiverged { found, expected }),
    })
}
