//! land_batch_checked_settling: land_batch_with under the repository's evidence rule (SPEC-land 10, "Where it is
//! checked"), with the landing merge's receipt paths settled to the side it merges onto.
//! No unit test: it answers through land_batch_with and missing_evidence, which run git; first_evidence_gap_tests
//! covers the refusal it builds. Covered by the landing_zit tests (evidence.rs)
//! land_batch_checked_refuses_a_squash_without_approval_and_lands_it_with_approval and
//! land_batch_checked_with_no_rule_or_an_empty_rule, through land_batch_checked, and (receipts.rs)
//! landing_settles_receipts_to_integration.

use crate::evidence::{missing_evidence, EvidenceChecked, EvidenceRule, EvidenceStage};
use crate::landing::{first_evidence_gap, land_batch_with, BatchLandAnswer, LandError};
use crate::squash::{LandRefs, Squash};
use gitio::{Git, Oid};
use join::{Receipts, Settled};
use std::ops::ControlFlow;

/// No rule (the config has no `evidence` key): NoRule, with nothing read or written. Otherwise land_batch_with,
/// settling the conflicted paths `receipts` matches, whose gate (run for a new landing only, after Repeat, Resume and
/// Busy are decided and before anything is written) asks missing_evidence for the rule's `land` items on the squash
/// commit: any missing is EvidenceMissing { commit: the squash commit, the missing items in rule order }, with
/// nothing written; else Done with land_batch_with's answer. `settled` is land_batch_with's, and empty for NoRule
/// and EvidenceMissing. A git failure reading the evidence is Git.
pub fn land_batch_checked_settling(
    git: &Git,
    refs: &LandRefs,
    squash: &Squash,
    actor: &str,
    rule: Option<&EvidenceRule>,
    receipts: &Receipts,
) -> Result<Settled<EvidenceChecked<BatchLandAnswer>>, LandError> {
    let Some(rule) = rule else {
        return Ok(Settled { answer: EvidenceChecked::NoRule, settled: Vec::new() });
    };
    let gate = |commit: &Oid| {
        let gaps = missing_evidence(git, rule, EvidenceStage::Land, std::slice::from_ref(commit));
        Ok(match first_evidence_gap(gaps.map_err(LandError::Git)?) {
            Some((commit, names)) => ControlFlow::Break(EvidenceChecked::EvidenceMissing { commit, names }),
            None => ControlFlow::Continue(()),
        })
    };
    Ok(match land_batch_with(git, refs, squash, actor, receipts, gate)? {
        Ok(Settled { answer, settled }) => Settled { answer: EvidenceChecked::Done(answer), settled },
        Err(refused) => Settled { answer: refused, settled: Vec::new() },
    })
}
