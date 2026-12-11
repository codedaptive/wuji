//! land_batch_checked_with_resolution: land_batch_checked_settling's twin, landing a squash whose landing merge
//! conflicts on a commit that resolves that conflict (SPEC-land 03, "A landing on a resolution").
//! No unit test: it answers through land_batch_with_target, land_evidence_gate and resolved_target, which run git.
//! Covered by the landing_zit tests in resolution.rs that land on a resolution.

use crate::evidence::{EvidenceChecked, EvidenceRule};
use crate::landing::{land_batch_with_target, land_evidence_gate, resolved_target, LandError, ResolvedLandAnswer};
use crate::squash::{LandRefs, Squash};
use gitio::{Git, Oid};
use join::{Receipts, Settled};

pub fn land_batch_checked_with_resolution(
    git: &Git,
    refs: &LandRefs,
    squash: &Squash,
    resolution: &Oid,
    actor: &str,
    rule: Option<&EvidenceRule>,
    receipts: &Receipts,
) -> Result<Settled<EvidenceChecked<ResolvedLandAnswer>>, LandError> {
    let Some(rule) = rule else {
        return Ok(Settled { answer: EvidenceChecked::NoRule, settled: Vec::new() });
    };
    let gate = |commit: &Oid| land_evidence_gate(git, rule, commit);
    let target = |onto: &Oid, name: &str, target| resolved_target(git, onto, squash, name, resolution, target);
    Ok(match land_batch_with_target(git, refs, squash, actor, receipts, gate, target)? {
        Ok(Settled { answer, settled }) => Settled { answer: EvidenceChecked::Done(answer), settled },
        Err(refused) => Settled { answer: refused, settled: Vec::new() },
    })
}
