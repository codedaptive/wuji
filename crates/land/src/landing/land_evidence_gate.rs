//! land_evidence_gate: a landing's gate under the repository's evidence rule (SPEC-land 10, "Where it is checked"),
//! asked by land_batch_checked_settling and land_batch_checked_with_resolution about the squash commit.
//! No unit test: it answers through missing_evidence, which runs git; first_evidence_gap_tests covers the refusal it
//! builds. Covered by the landing_zit tests evidence.rs
//! land_batch_checked_refuses_a_squash_without_approval_and_lands_it_with_approval and resolution.rs
//! missing_squash_evidence_refuses_resolved_landing.

use crate::evidence::{missing_evidence, EvidenceChecked, EvidenceRule, EvidenceStage};
use crate::landing::{first_evidence_gap, LandError};
use gitio::{Git, Oid};
use std::ops::ControlFlow;

/// Asks missing_evidence for `rule`'s `land` items on `commit`: any missing is Break(EvidenceMissing { commit, the
/// missing items in rule order }); else Continue. A git failure reading the evidence is Git.
pub(crate) fn land_evidence_gate<A>(
    git: &Git,
    rule: &EvidenceRule,
    commit: &Oid,
) -> Result<ControlFlow<EvidenceChecked<A>>, LandError> {
    let gaps = missing_evidence(git, rule, EvidenceStage::Land, std::slice::from_ref(commit));
    Ok(match first_evidence_gap(gaps.map_err(LandError::Git)?) {
        Some((commit, names)) => ControlFlow::Break(EvidenceChecked::EvidenceMissing { commit, names }),
        None => ControlFlow::Continue(()),
    })
}
