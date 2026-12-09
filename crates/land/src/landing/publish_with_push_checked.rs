//! publish_with_push_checked: publish_with_gate under the repository's evidence rule (SPEC-land 10, "Where it is
//! checked"), with a remote found elsewhere taken in unjudged. It takes no lock: the caller holds `land` and has run
//! recover.
//! No unit test: it answers through publish_with_gate and evidence_gate, which run git; first_evidence_gap_tests
//! covers the refusal it builds. Covered by the publish_zit tests (evidence.rs, through publish_checked)
//! publish_checked_without_a_rule_answers_no_rule_and_publishes_nothing,
//! publish_checked_refuses_a_tip_without_ccjin_proven, publish_checked_refuses_a_member_without_approval,
//! publish_checked_publishes_with_both_records_and_the_remote_holds_them,
//! a_moved_remote_with_its_evidence_is_taken_in_with_its_records and
//! a_moved_remote_without_its_evidence_is_not_taken_in.

use crate::evidence::EvidenceRule;
use crate::landing::{evidence_gate, publish_with_gate, CheckedPublish, Judging, PublishError, PublishOutcome};
use crate::squash::LandRefs;
use gitio::Git;

/// No rule (the config has no `evidence` key): NoRule, with nothing read or written. Otherwise publish_with_gate
/// with Judging::Off (a remote elsewhere is OriginMoved, an absent one RemoteMissing), whose gate is evidence_gate:
/// - before the landing is published (the push; with push off, step 2): the rule's `publish` items on the batch tip
///   and its `land` items on each member's squash; the first gap is EvidenceMissing: nothing pushed, nothing moved,
///   no push intent opened. A repeat whose push already landed is not checked again.
/// - after a remote someone else moved is fetched to F with its evidence refs: the rule's `publish` items on F. Any
///   missing is OriginUnevidenced { found: F, the missing items }: the local origin is not moved and nothing is backed
///   out, so the landing stays in flight.
///
/// Otherwise Done with publish_with_gate's outcome. A git failure reading the evidence is Git.
pub fn publish_with_push_checked(
    git: &Git,
    refs: &LandRefs,
    actor: &str,
    push: bool,
    rule: Option<&EvidenceRule>,
) -> Result<CheckedPublish<PublishOutcome>, PublishError> {
    let Some(rule) = rule else {
        return Ok(CheckedPublish::NoRule);
    };
    let answer = publish_with_gate(git, refs, actor, push, Judging::Off, |at| evidence_gate(git, rule, at))?;
    Ok(answer.map_or_else(|refused| refused, CheckedPublish::Done))
}
