//! publish_hotfix_with: a hotfix publish with its step 1 given (SPEC-land 11), publish_hotfix_recorded's run. It
//! takes no lock: the caller holds `land` and has run recover.
//! No unit test: it runs git, reads the landing state and writes the op log; decide_hotfix_tests,
//! integration_follows_tests, fetched_gap_tests and hotfix_op_tests cover its decisions. Covered through
//! publish_hotfix_recorded by tests/hotfix_zit: publishing.rs, batch.rs, refusals.rs, intents.rs, moved_remote.rs,
//! kills.rs, after_hotfix.rs and judged_remote.rs.

use crate::evidence::{evidence_for, missing_names, EvidenceRule, HotfixRule};
use crate::hotfix::{
    apply_hotfix_op, decide_hotfix, hotfix_change_id, hotfix_op, integration_follows, HotfixOutcome, HotfixRun,
    HotfixStep,
};
use crate::landing::{
    read_landing_state, read_push_intent, CheckedPublish, PublishError, PushIntentState, PushStepError,
};
use crate::squash::{read_tip, LandRefs};
use gitio::{Git, Oid};
use oplog::{new_op_id, unix_now, OpPhase};
use std::path::Path;

/// Step 2's op kind.
const KIND: &str = "publish-hotfix";

/// A hotfix publish, each CheckedPublish answer passed through `done`. In order:
/// - No `rule` (the config has no `evidence` key) or no `hotfix_rule` (no `hotfix` list in it): NoRule, nothing read.
/// - Reads the local origin O, the hotfix H's parents, integration and whether a landing state exists, then
///   decide_hotfix: O at H is the repeat of a run whose step 2 ran, Published with integration_followed when
///   integration stands at H and pushed when the push intent for H's parent to H reads Done (a push-off run has
///   none), nothing written; parents not exactly [O], NotOnOrigin; H not holding every hotfix item,
///   EvidenceMissing { commit: H, the items it does not hold, in rule order }. None of these pushes, moves or opens
///   anything.
/// - The run's change ID (hotfix_change_id). Push on: `remote_step` (step 1) with the run, `rule` and the hotfix
///   rule's names; Some(answer) is the answer, step 2 not run. Push off: the push intent for O to H still open
///   (read_push_intent) is PushIntent { phase: Intent }, nothing changed.
/// - Step 2: one `publish-hotfix` op moves O to H, integration with it when integration_follows (no landing state and
///   integration at O): Published { origin: H, integration_followed, pushed: the hotfix's push intent reads Done, on
///   either setting }.
///
/// No squash ref is deleted and no landing state written; origin only moves forward (every move protected, the push
/// leased).
// Nine arguments: the seven a hotfix publish takes (git, refs, actor, push, both rules, the hotfix), the step 1 and
// the answer's wrapper.
#[allow(clippy::too_many_arguments)]
pub(crate) fn publish_hotfix_with<A>(
    git: &Git,
    refs: &LandRefs,
    actor: &str,
    push: bool,
    rule: Option<&EvidenceRule>,
    hotfix_rule: Option<&HotfixRule>,
    hotfix: &Oid,
    remote_step: impl FnOnce(&HotfixRun<'_>, &EvidenceRule, &[String]) -> Result<Option<A>, PushStepError>,
    done: impl Fn(CheckedPublish<HotfixOutcome>) -> A,
) -> Result<A, PushStepError> {
    let (Some(rule), Some(hotfix_rule)) = (rule, hotfix_rule) else {
        return Ok(done(CheckedPublish::NoRule));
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
        HotfixStep::Repeat => return Ok(done(repeated(&common, refs, hotfix, &info.parents, &integration)?)),
        HotfixStep::NotOnOrigin => {
            return Ok(done(CheckedPublish::Done(HotfixOutcome::NotOnOrigin { parents: info.parents, origin })))
        }
        HotfixStep::EvidenceMissing { names } => {
            return Ok(done(CheckedPublish::EvidenceMissing { commit: hotfix.clone(), names }))
        }
    }
    let change_id = hotfix_change_id(git, &info.message)?;
    let follows = integration_follows(landing, &integration, &origin);
    let run = HotfixRun { git, common: &common, refs, actor, origin: &origin, hotfix, follows, change_id: &change_id };
    if push {
        if let Some(answer) = remote_step(&run, rule, hotfix_names)? {
            return Ok(answer);
        }
    } else if let PushIntentState::Open { op_id } = read_push_intent(&common, refs, hotfix)? {
        return Err(PublishError::PushIntent { op_id, phase: OpPhase::Intent }.into());
    }
    let op = hotfix_op(KIND, refs, &origin, hotfix, follows, &change_id, new_op_id(), actor, unix_now());
    apply_hotfix_op(&run, &op)?;
    let pushed = read_push_intent(&common, refs, hotfix)? == PushIntentState::Done;
    let published = HotfixOutcome::Published { origin: hotfix.clone(), integration_followed: follows, pushed };
    Ok(done(CheckedPublish::Done(published)))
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
