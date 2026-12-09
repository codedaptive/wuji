//! land_batch_checked: land_batch_checked_settling with a matcher that matches nothing, so no path is settled.
//! No unit test: it answers through land_batch_checked_settling, which runs git. Covered by the landing_zit tests
//! (evidence.rs) land_batch_checked_refuses_a_squash_without_approval_and_lands_it_with_approval and
//! land_batch_checked_with_no_rule_or_an_empty_rule, and the other landing_zit tests that land through it.

use crate::evidence::{EvidenceChecked, EvidenceRule};
use crate::landing::{land_batch_checked_settling, BatchLandAnswer, LandError};
use crate::squash::{LandRefs, Squash};
use gitio::Git;
use join::Receipts;
use std::path::Path;

/// land_batch_checked_settling's answer with no receipt paths: NoRule with no rule, EvidenceMissing when the rule's
/// `land` items are missing on the squash commit, else Done with land_batch_with's answer.
pub fn land_batch_checked(
    git: &Git,
    refs: &LandRefs,
    squash: &Squash,
    actor: &str,
    rule: Option<&EvidenceRule>,
) -> Result<EvidenceChecked<BatchLandAnswer>, LandError> {
    Ok(land_batch_checked_settling(git, refs, squash, actor, rule, &Receipts(&|_: &Path| false))?.answer)
}
