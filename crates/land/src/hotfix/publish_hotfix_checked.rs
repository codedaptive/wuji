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

use crate::evidence::{EvidenceRule, HotfixRule};
use crate::hotfix::{moved_remote_step, publish_hotfix_with, HotfixOutcome};
use crate::landing::{CheckedPublish, PublishError};
use crate::squash::LandRefs;
use gitio::{Git, Oid};

/// publish_hotfix_with with moved_remote_step as step 1, its errors as PublishError (a push intent's close failing
/// after the push answered is that close's Oplog error). In order:
/// - No `rule` (the config has no `evidence` key) or no `hotfix_rule` (no `hotfix` list in it): NoRule, nothing read.
/// - Reads the local origin O, the hotfix H's parents, integration and whether a landing state exists, then
///   decide_hotfix: O at H is the repeat of a run whose step 2 ran, Published with integration_followed when
///   integration stands at H and pushed when the push intent for H's parent to H reads Done (a push-off run has
///   none), nothing written; parents not exactly [O], NotOnOrigin; H not holding every hotfix item,
///   EvidenceMissing { commit: H, the items it does not hold, in rule order }. None of these pushes, moves or opens
///   anything.
/// - The run's change ID (hotfix_change_id). Push off: the push intent for O to H still open (read_push_intent) is
///   PushIntent { phase: Intent }, nothing changed. Push on, step 1 (moved_remote_step): pushed, or the remote
///   already at or past H; a remote someone else moved is caught up (catch_up_origin) and answered, step 2 not run.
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
    publish_hotfix_with(git, refs, actor, push, rule, hotfix_rule, hotfix, moved_remote_step, |checked| checked)
        .map_err(PublishError::from)
}
