use crate::hotfix::{catch_up_origin, decide_hotfix_remote, judge_push_answer, HotfixRemote, HotfixRun};
use crate::landing::{evidence_pushes, PushResult, PushStepError, RemoteStand};
use crate::origin::{push_guarded_origin, read_origin_judged, IncomingLayout, OriginPush};
use wuji_api::{GitFolder, GitHistory, GitObjects, GitRefs, GitRemote, GitRepo, LogOps};
use wuji_types::{EvidenceRule, HotfixJudged, Oid, PublishError};

fn push<
    G: ?Sized + GitRefs + GitObjects + GitHistory + GitRemote,
    L: ?Sized + LogOps,
    G2: ?Sized + GitRepo + GitRefs + GitObjects + GitFolder,
    L2: LogOps,
>(
    run: &HotfixRun<'_, G, L, G2, L2>,
    lease: Option<&Oid>,
) -> Result<PushResult, PushStepError> {
    let evidence = evidence_pushes(run.git, [run.hotfix]).map_err(PublishError::Git)?;
    let push = OriginPush {
        refs: run.refs,
        actor: run.actor,
        change_id: run.change_id,
        expected: run.origin_tip,
        new: run.hotfix,
        verb: "publish-hotfix",
        layout: IncomingLayout::Named,
    };
    push_guarded_origin(run.git, run.log, run.origin, run.fs, &push, lease, evidence)
}

pub(crate) fn judged_remote_step<
    G: ?Sized + GitRefs + GitObjects + GitHistory + GitRemote,
    L: ?Sized + LogOps,
    G2: ?Sized + GitRepo + GitRefs + GitObjects + GitFolder,
    L2: LogOps,
>(
    run: &HotfixRun<'_, G, L, G2, L2>,
    rule: &EvidenceRule,
    hotfix_names: &[String],
    catch_up: bool,
) -> Result<Option<HotfixJudged>, PushStepError> {
    let (remote, landed, stand) =
        read_origin_judged(run.git, run.log, run.origin, run.refs, run.origin_tip, run.hotfix, "publish-hotfix")?;
    let result = match decide_hotfix_remote(landed, remote.as_ref(), run.origin_tip, stand.as_ref(), catch_up) {
        HotfixRemote::Landed => PushResult::Pushed,
        HotfixRemote::Push { lease } => match judge_push_answer(push(run, lease.as_ref()))? {
            Ok(result) => result,
            Err(judged) => return Ok(Some(judged)),
        },
        HotfixRemote::TakeIn => PushResult::Moved,
        HotfixRemote::Stood(stand) => PushResult::Stood(stand),
    };
    let expected = run.origin_tip.clone();
    Ok(match result {
        PushResult::Pushed => None,
        PushResult::Moved => Some(HotfixJudged::Checked(catch_up_origin(run, rule, hotfix_names)?)),
        PushResult::Stood(RemoteStand::Behind { found }) => Some(HotfixJudged::RemoteBehind { found, expected }),
        PushResult::Stood(RemoteStand::Diverged { found }) => Some(HotfixJudged::RemoteDiverged { found, expected }),
    })
}
