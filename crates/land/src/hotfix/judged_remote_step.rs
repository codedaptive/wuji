use crate::evidence::EvidenceRule;
use crate::hotfix::{
    catch_up_origin, decide_hotfix_remote, guarded_origin, judge_push_answer, push_guarded_origin, HotfixJudged,
    HotfixRefusal, HotfixRemote, HotfixRun,
};
use crate::landing::{
    evidence_pushes, judge_remote, push_landed, push_moving, remote_origin, settle_push_intent, PublishError,
    PushResult, PushStepError, RemoteStand,
};
use gitio::Oid;

fn push(
    run: &HotfixRun<'_>,
    lease: Option<&Oid>,
) -> Result<Result<PushResult, (String, HotfixRefusal)>, PushStepError> {
    let evidence = evidence_pushes(run.git, [run.hotfix]).map_err(PublishError::Git)?;
    match guarded_origin(run.git, &run.refs.remote)? {
        Some(path) => push_guarded_origin(run, &path, lease, evidence),
        None => push_moving(
            run.git, run.common, run.refs, run.origin, lease, run.hotfix, run.change_id, evidence, run.actor,
        )
        .map(Ok),
    }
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
