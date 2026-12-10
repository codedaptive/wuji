//! land_batch_checked_with_resolution: land_batch_checked_settling's twin, landing a squash whose landing merge
//! conflicts on a commit that resolves that conflict (SPEC-land 03, "A landing on a resolution").
//! No unit test: it answers through land_batch_with_target, land_evidence_gate and resolved_target, which run git.
//! Covered by the landing_zit tests in resolution.rs that land on a resolution.

use crate::evidence::{EvidenceChecked, EvidenceRule};
use crate::landing::{land_batch_with_target, land_evidence_gate, resolved_target, LandError, ResolvedLandAnswer};
use crate::squash::{LandRefs, Squash};
use gitio::{Git, Oid};
use join::{Receipts, Settled};

/// No rule (the config has no `evidence` key): NoRule, with nothing read or written. Otherwise it decides as
/// land_batch_checked_settling does, in the same order, with the same gate on the squash commit (land_evidence_gate:
/// EvidenceMissing, nothing written); land_batch_with_target's own answers (Landed for a repeat or a resume, Busy,
/// ZoneInBatch) come inside Batch. A new landing's target goes through resolved_target with `resolution`: a
/// fast-forward or clean merge is NotConflicted, a resolution changing a path the merge did not conflict on is
/// OutsideConflicts, both with nothing written, and a gitlink at a conflicted path (or an empty folder) is
/// LandError::Git with no landing state written (git objects only); a folder holding files there is
/// OutsideConflicts naming its nested paths; else the landing merge commit with the resolution's tree is landed
/// as the batch's newest member, which records the resolution, and its `land` op carries the resolution's values:
/// Batch(Landed). `settled` is land_batch_with_target's, and empty for NoRule and EvidenceMissing.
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
    let target = |onto: &Oid, zone: &str, target| resolved_target(git, onto, squash, zone, resolution, target);
    Ok(match land_batch_with_target(git, refs, squash, actor, receipts, gate, target)? {
        Ok(Settled { answer, settled }) => Settled { answer: EvidenceChecked::Done(answer), settled },
        Err(refused) => Settled { answer: refused, settled: Vec::new() },
    })
}
