use crate::evidence::{EvidenceChecked, EvidenceRule};
use crate::landing::{land_batch_with_target, land_evidence_gate, resolved_target, LandError, ResolvedLandAnswer};
use crate::squash::{LandRefs, Squash};
use wuji_api::{FileSystem, GitHistory, GitObjects, GitRefs, GitRepo, JoinOps, LogOps};
use wuji_types::{Oid, Receipts, Settled};

#[allow(clippy::too_many_arguments)]
pub fn land_batch_checked_with_resolution<
    G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory,
    L: ?Sized + LogOps,
    J: ?Sized + JoinOps,
>(
    git: &G,
    log: &L,
    join: &J,
    fs: &dyn FileSystem,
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
    Ok(match land_batch_with_target(git, log, join, fs, refs, squash, actor, receipts, gate, target)? {
        Ok(Settled { answer, settled }) => Settled { answer: EvidenceChecked::Done(answer), settled },
        Err(refused) => Settled { answer: refused, settled: Vec::new() },
    })
}
