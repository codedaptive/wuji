//! judged_remote_step: publish_hotfix_recorded's step 1, which judges a remote it does not push to against the local
//! origin (SPEC-land 11, "Step 1"; 04 "Step 1").
//! No unit test: it reads, fetches and pushes to the remote and writes the op log; its decision is
//! decide_hotfix_remote (decide_hotfix_remote_tests). Covered by tests/hotfix_zit/judged_remote.rs (behind and absent,
//! then caught up; diverged with either setting; a remote diverged while the push was refused; a remote containing O
//! taken in; the close failing after the push).

use crate::evidence::EvidenceRule;
use crate::hotfix::{catch_up_origin, decide_hotfix_remote, HotfixJudged, HotfixRemote, HotfixRun};
use crate::landing::{
    evidence_pushes, judge_remote, push_landed, push_moving, remote_origin, settle_push_intent, PublishError,
    PushResult, PushStepError, RemoteStand,
};

/// Step 1, judged. The remote's origin is read and whether the hotfix already landed there (push_landed: at or past
/// H); a push intent an earlier run left open for H is closed from it first (settle_push_intent). A remote neither
/// landed nor at the local origin O (absent included) is judged against O (judge_remote), then decide_hotfix_remote:
/// - Landed, or a push that lands: None, go on to step 2.
/// - Push: H with the hotfix's evidence refs (evidence_pushes), leased at O, or with `catch_up` at the behind
///   remote's `found` (absent: the branch is created), carrying the local origin's unpushed commits; a refused push
///   is judged against O (push_moving).
/// - A remote containing O, found so or by a refused push: Some(Checked(catch_up_origin's answer)).
/// - Behind (absent included) without `catch_up`: Some(RemoteBehind { found, expected: O }); diverged, on either
///   setting: Some(RemoteDiverged { found, expected: O }). Nothing is pushed, fetched into the origin or moved: a
///   remote behind is never fast-forwarded into the local origin, which would move it backward.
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
        HotfixRemote::Push { lease } => {
            let evidence = evidence_pushes(run.git, [run.hotfix]).map_err(PublishError::Git)?;
            let (git, common, refs, origin, lease) = (run.git, run.common, run.refs, run.origin, lease.as_ref());
            push_moving(git, common, refs, origin, lease, run.hotfix, run.change_id, evidence, run.actor)?
        }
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
