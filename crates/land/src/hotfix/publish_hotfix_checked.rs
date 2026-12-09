//! publish_hotfix_checked: a fix published on its own, one commit on origin's tip with its own evidence, while a batch
//! in flight stays as it is (SPEC-land 11). It takes no lock: the caller holds `land` and has run recover.
//! No unit test: it runs git, reads the landing state and writes the op log; decide_hotfix_tests,
//! integration_follows_tests, fetched_gap_tests and hotfix_op_tests cover its decisions. Covered by tests/hotfix_zit:
//! publishing.rs hotfix_pushes_evidence_and_moves_both_branches_in_one_op and
//! hotfix_trailer_change_id_is_used_for_push_and_publish, batch.rs
//! in_flight_batch_is_preserved_then_relanded_on_the_hotfix, refusals.rs (wrong_parent, missing_names_in_rule_order,
//! missing_hotfix_rule, missing_evidence_rule and their _when_main_is_hotfix repeats: NoRule before any read),
//! intents.rs (an open intent: closed failed then pushed, closed done with no second push, refused on push off),
//! moved_remote.rs (both cases), kills.rs killed_between_push_and_local_move_recovers_once and after_hotfix.rs.

use crate::evidence::{evidence_for, missing_names, EvidenceRule, HotfixRule};
use crate::hotfix::{
    apply_hotfix_op, catch_up_origin, decide_hotfix, hotfix_change_id, hotfix_op, integration_follows, HotfixOutcome,
    HotfixRun, HotfixStep,
};
use crate::landing::{
    evidence_pushes, push_landed, push_moving, read_landing_state, read_push_intent, remote_origin, settle_push_intent,
    CheckedPublish, PublishError, PushIntentState, PushResult,
};
use crate::squash::{read_tip, LandRefs};
use gitio::{Git, Oid};
use oplog::{new_op_id, unix_now, OpPhase};
use std::path::Path;

/// Step 2's op kind.
const KIND: &str = "publish-hotfix";

/// In order:
/// - No `rule` (the config has no `evidence` key) or no `hotfix_rule` (no `hotfix` list in it): NoRule, nothing read.
/// - Reads the local origin O, the hotfix H's parents, integration and whether a landing state exists, then
///   decide_hotfix: O at H is the repeat of a run whose step 2 ran, Published with integration_followed when
///   integration stands at H and pushed when the push intent for H's parent to H reads Done (a push-off run has
///   none), nothing written; parents not exactly [O], NotOnOrigin; H not holding every hotfix item,
///   EvidenceMissing { commit: H, the items it does not hold, in rule order }. None of these pushes, moves or opens
///   anything.
/// - The run's change ID (hotfix_change_id). Push off: the push intent for O to H still open (read_push_intent) is
///   PushIntent { phase: Intent }, nothing changed. Push on, step 1 (remote_step): pushed, or the remote already at
///   or past H; a remote someone else moved is caught up (catch_up_origin) and answered, step 2 not run.
/// - Step 2: one `publish-hotfix` op moves the local origin O to H, integration with it when integration_follows
///   (no landing state and integration at O): Published { origin: H, integration_followed, pushed: the hotfix's push
///   intent reads Done, on either setting }.
///
/// No squash ref is deleted and no landing state written; origin only moves forward (every move protected, the push
/// leased).
pub fn publish_hotfix_checked(
    git: &Git,
    refs: &LandRefs,
    actor: &str,
    push: bool,
    rule: Option<&EvidenceRule>,
    hotfix_rule: Option<&HotfixRule>,
    hotfix: &Oid,
) -> Result<CheckedPublish<HotfixOutcome>, PublishError> {
    let (Some(rule), Some(hotfix_rule)) = (rule, hotfix_rule) else {
        return Ok(CheckedPublish::NoRule);
    };
    let common = git.common_dir().map_err(PublishError::Git)?;
    let origin = read_tip(git, &format!("refs/heads/{}", refs.origin_branch)).map_err(PublishError::Squash)?;
    let info = git.commit_info(hotfix).map_err(PublishError::Git)?;
    let integration = read_tip(git, &format!("refs/heads/{}", refs.integration_branch)).map_err(PublishError::Squash)?;
    let landing = read_landing_state(&common).map_err(PublishError::State)?.is_some();
    let hotfix_names = hotfix_rule.names.as_slice();
    let lacked = |names: &[String]| {
        evidence_for(git, hotfix).map(|entries| missing_names(names, &entries)).map_err(PublishError::Git)
    };
    match decide_hotfix(&origin, hotfix, &info.parents, hotfix_names, lacked)? {
        HotfixStep::Publish => {}
        HotfixStep::Repeat => return repeated(&common, refs, hotfix, &info.parents, &integration),
        HotfixStep::NotOnOrigin => {
            return Ok(CheckedPublish::Done(HotfixOutcome::NotOnOrigin { parents: info.parents, origin }))
        }
        HotfixStep::EvidenceMissing { names } => {
            return Ok(CheckedPublish::EvidenceMissing { commit: hotfix.clone(), names })
        }
    }
    let change_id = hotfix_change_id(git, &info.message)?;
    let follows = integration_follows(landing, &integration, &origin);
    let run = HotfixRun { git, common: &common, refs, actor, origin: &origin, hotfix, follows, change_id: &change_id };
    if push {
        if let Some(caught_up) = remote_step(&run, rule, hotfix_names)? {
            return Ok(caught_up);
        }
    } else if let PushIntentState::Open { op_id } = read_push_intent(&common, refs, hotfix)? {
        return Err(PublishError::PushIntent { op_id, phase: OpPhase::Intent });
    }
    let op = hotfix_op(KIND, refs, &origin, hotfix, follows, &change_id, new_op_id(), actor, unix_now());
    apply_hotfix_op(&run, &op)?;
    let pushed = read_push_intent(&common, refs, hotfix)? == PushIntentState::Done;
    Ok(CheckedPublish::Done(HotfixOutcome::Published { origin: hotfix.clone(), integration_followed: follows, pushed }))
}

/// Step 1. The remote's origin is read and whether the hotfix already landed there (push_landed: at or past H); a
/// push intent an earlier run left open for O to H is closed from it first (settle_push_intent). Landed: None, go
/// on. No origin branch on the remote: RemoteMissing. At O: H pushed leased at O with the hotfix's evidence refs
/// (evidence_pushes, push_moving); Pushed is None. Anywhere else, or the push finding the remote moved:
/// Some(catch_up_origin's answer).
fn remote_step(
    run: &HotfixRun<'_>,
    rule: &EvidenceRule,
    hotfix_names: &[String],
) -> Result<Option<CheckedPublish<HotfixOutcome>>, PublishError> {
    let remote = remote_origin(run.git, run.refs)?;
    let landed = push_landed(run.git, run.refs, remote.as_ref(), run.origin, run.hotfix)?;
    settle_push_intent(run.common, run.refs, run.hotfix, remote.as_ref(), landed)?;
    let result = match remote {
        _ if landed => PushResult::Pushed,
        None => {
            return Err(PublishError::RemoteMissing {
                remote: run.refs.remote.clone(),
                refname: format!("refs/heads/{}", run.refs.origin_branch),
            })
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

/// The repeat: the local origin already at the hotfix. pushed reads the push intent to the hotfix (from its one
/// parent, the origin it was published onto); a hotfix without exactly one parent has none.
fn repeated(
    common: &Path,
    refs: &LandRefs,
    hotfix: &Oid,
    parents: &[Oid],
    integration: &Oid,
) -> Result<CheckedPublish<HotfixOutcome>, PublishError> {
    let pushed = match parents {
        [_] => read_push_intent(common, refs, hotfix)? == PushIntentState::Done,
        _ => false,
    };
    let integration_followed = integration == hotfix;
    Ok(CheckedPublish::Done(HotfixOutcome::Published { origin: hotfix.clone(), integration_followed, pushed }))
}
