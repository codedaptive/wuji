//! publish_hotfix_recorded: the one hotfix entry point, whose step 1 judges the remote against the local origin, with
//! a push the op log did not record told apart (SPEC-land 11 "publish_hotfix_recorded"; 04 "A push not recorded").
//! It takes no lock: the caller holds `land` and has run recover.
//! No unit test: it runs git, reads the landing state and writes the op log; decide_hotfix_tests,
//! integration_follows_tests, fetched_gap_tests and hotfix_op_tests cover its decisions. Covered by tests/hotfix_zit:
//! publishing.rs, batch.rs, refusals.rs, intents.rs, moved_remote.rs, kills.rs, after_hotfix.rs and judged_remote.rs.

use crate::evidence::{evidence_for, missing_names, EvidenceRule, HotfixRule};
use crate::hotfix::{
    apply_hotfix_op, decide_hotfix, hotfix_change_id, hotfix_op, integration_follows, judged_remote_step,
    HotfixJudged, HotfixOutcome, HotfixRun, HotfixStep,
};
use crate::landing::{
    read_landing_state, read_push_intent, CheckedPublish, PublishError, PublishRecordedError, PushIntentState,
    PushStepError,
};
use crate::squash::{read_tip, LandRefs};
use gitio::{Git, Oid};
use oplog::{new_op_id, unix_now, OpPhase};
use std::path::Path;

/// Step 2's op kind.
const KIND: &str = "publish-hotfix";

/// A hotfix publish. In order:
/// - No `rule` (the config has no `evidence` key) or no `hotfix_rule` (no `hotfix` list in it): Checked(NoRule),
///   nothing read.
/// - Reads the local origin O, the hotfix H's parents, integration and whether a landing state exists, then
///   decide_hotfix: O at H is the repeat of a run whose step 2 ran, Published with integration_followed when
///   integration stands at H and pushed when the push intent for H's parent to H reads Done (a push-off run has
///   none), nothing written; parents not exactly [O], NotOnOrigin; H not holding every hotfix item,
///   EvidenceMissing { commit: H, the items it does not hold, in rule order }. None of these pushes, moves or opens
///   anything.
/// - The run's change ID (hotfix_change_id). Push on, step 1 (judged_remote_step): the remote at or past H, nothing
///   to push; at O, H pushed leased at O with its evidence refs. Otherwise it is judged against O. Containing O, it
///   is taken in (catch_up_origin) and Checked answers, step 2 not run; strictly behind O, or with no origin branch,
///   RemoteBehind { found, expected: O }; neither, RemoteDiverged { found, expected: O }; for both nothing is
///   pushed, fetched into the origin or moved. With `catch_up` a remote behind is pushed to instead, leased at
///   `found` (creating the branch when absent), carrying the local origin's unpushed commits with H and its evidence
///   refs. Push off: `catch_up` changes nothing, and the push intent for O to H still open (read_push_intent) is
///   PushIntent { phase: Intent }, nothing changed.
/// - Step 2: one `publish-hotfix` op moves O to H, integration with it when integration_follows (no landing state and
///   integration at O): Published { origin: H, integration_followed, pushed: the hotfix's push intent reads Done, on
///   either setting }.
///
/// No squash ref is deleted and no landing state written; origin only moves forward (every move protected, the push
/// leased). Errors as Publish, except the push intent's close failing after the push answered (a held op log
/// included, a refused push included): PushNotRecorded { op_id, pushed }, `pushed` whether the remote took the
/// hotfix; the intent stays open and the local origin has not moved.
// Eight arguments: git, refs, actor, push, catch_up, both rules and the hotfix, as cli passes them.
#[allow(clippy::too_many_arguments)]
pub fn publish_hotfix_recorded(
    git: &Git,
    refs: &LandRefs,
    actor: &str,
    push: bool,
    catch_up: bool,
    rule: Option<&EvidenceRule>,
    hotfix_rule: Option<&HotfixRule>,
    hotfix: &Oid,
) -> Result<HotfixJudged, PublishRecordedError> {
    publish(git, refs, actor, push, catch_up, rule, hotfix_rule, hotfix).map_err(PublishRecordedError::from)
}

/// The run, answering PushStepError so `?` lifts each PublishError into it.
#[allow(clippy::too_many_arguments)]
fn publish(
    git: &Git,
    refs: &LandRefs,
    actor: &str,
    push: bool,
    catch_up: bool,
    rule: Option<&EvidenceRule>,
    hotfix_rule: Option<&HotfixRule>,
    hotfix: &Oid,
) -> Result<HotfixJudged, PushStepError> {
    let (Some(rule), Some(hotfix_rule)) = (rule, hotfix_rule) else {
        return Ok(HotfixJudged::Checked(CheckedPublish::NoRule));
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
    let checked = HotfixJudged::Checked;
    match decide_hotfix(&origin, hotfix, &info.parents, hotfix_names, lacked)? {
        HotfixStep::Publish => {}
        HotfixStep::Repeat => return Ok(checked(repeated(&common, refs, hotfix, &info.parents, &integration)?)),
        HotfixStep::NotOnOrigin => {
            return Ok(checked(CheckedPublish::Done(HotfixOutcome::NotOnOrigin { parents: info.parents, origin })))
        }
        HotfixStep::EvidenceMissing { names } => {
            return Ok(checked(CheckedPublish::EvidenceMissing { commit: hotfix.clone(), names }))
        }
    }
    let change_id = hotfix_change_id(git, &info.message)?;
    let follows = integration_follows(landing, &integration, &origin);
    let run = HotfixRun { git, common: &common, refs, actor, origin: &origin, hotfix, follows, change_id: &change_id };
    if push {
        if let Some(answer) = judged_remote_step(&run, rule, hotfix_names, catch_up)? {
            return Ok(answer);
        }
    } else if let PushIntentState::Open { op_id } = read_push_intent(&common, refs, hotfix)? {
        return Err(PublishError::PushIntent { op_id, phase: OpPhase::Intent }.into());
    }
    let op = hotfix_op(KIND, refs, &origin, hotfix, follows, &change_id, new_op_id(), actor, unix_now());
    apply_hotfix_op(&run, &op)?;
    let pushed = read_push_intent(&common, refs, hotfix)? == PushIntentState::Done;
    let published = HotfixOutcome::Published { origin: hotfix.clone(), integration_followed: follows, pushed };
    Ok(HotfixJudged::Checked(CheckedPublish::Done(published)))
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
