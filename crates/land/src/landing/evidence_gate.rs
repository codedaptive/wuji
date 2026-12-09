//! evidence_gate: publish's gate under the repository's evidence rule (SPEC-land 10, "Where it is checked"), shared
//! by publish_with_push_checked and publish_with_push_judged.
//! No unit test: it answers through missing_evidence, which runs git; first_evidence_gap_tests covers the refusal it
//! builds. Covered by the publish_zit tests (evidence.rs, through publish_checked)
//! publish_checked_refuses_a_tip_without_ccjin_proven, publish_checked_refuses_a_member_without_approval,
//! publish_checked_publishes_with_both_records_and_the_remote_holds_them,
//! a_moved_remote_with_its_evidence_is_taken_in_with_its_records and
//! a_moved_remote_without_its_evidence_is_not_taken_in.

use crate::evidence::{missing_evidence, EvidenceRule, EvidenceStage};
use crate::landing::{first_evidence_gap, CheckedPublish, PublishError, PublishGate, PublishOutcome};
use gitio::{Git, Oid};
use std::ops::ControlFlow;
use std::slice::from_ref;

/// Checks with missing_evidence, by where publish asks:
/// - Publish (before the push, the catch-up, or with push off step 2): the rule's `publish` items on the batch tip
///   (the newest member's integration), then its `land` items on each member's squash in landing order. The first
///   commit not holding every one is EvidenceMissing { commit, the items it does not hold, in rule order }.
/// - Fetched (a remote someone else moved, fetched to F with its evidence refs): the rule's `publish` items on F. Any
///   missing is OriginUnevidenced { found: F, the missing items }.
/// - Stood: Continue; the evidence rule has nothing to say about a remote that stands.
///
/// Otherwise Continue. A git failure reading the evidence is Git.
pub(crate) fn evidence_gate(
    git: &Git,
    rule: &EvidenceRule,
    at: PublishGate<'_>,
) -> Result<ControlFlow<CheckedPublish<PublishOutcome>>, PublishError> {
    let missing =
        |stage: EvidenceStage, commits: &[Oid]| missing_evidence(git, rule, stage, commits).map_err(PublishError::Git);
    Ok(match at {
        PublishGate::Publish { state } => {
            let mut gaps = missing(EvidenceStage::Publish, from_ref(&state.newest.integration))?;
            let squashes: Vec<Oid> = state.members().map(|member| member.squash.clone()).collect();
            gaps.extend(missing(EvidenceStage::Land, &squashes)?);
            match first_evidence_gap(gaps) {
                Some((commit, names)) => ControlFlow::Break(CheckedPublish::EvidenceMissing { commit, names }),
                None => ControlFlow::Continue(()),
            }
        }
        PublishGate::Fetched { found } => match first_evidence_gap(missing(EvidenceStage::Publish, from_ref(found))?) {
            Some((found, names)) => ControlFlow::Break(CheckedPublish::OriginUnevidenced { found, names }),
            None => ControlFlow::Continue(()),
        },
        PublishGate::Stood { .. } => ControlFlow::Continue(()),
    })
}
