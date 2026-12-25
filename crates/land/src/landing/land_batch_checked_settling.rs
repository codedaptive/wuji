use crate::landing::{land_batch_with, land_evidence_gate};
use wuji_api::{FileSystem, GitHistory, GitObjects, GitRefs, GitRepo, JoinOps, LogOps};
use wuji_types::{
    BatchLandAnswer, EvidenceChecked, EvidenceRule, LandError, LandRefs, Oid, Receipts, Settled, Squash,
};

#[allow(clippy::too_many_arguments)]
pub fn land_batch_checked_settling<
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
    actor: &str,
    rule: Option<&EvidenceRule>,
    receipts: &Receipts,
) -> Result<Settled<EvidenceChecked<BatchLandAnswer>>, LandError> {
    let Some(rule) = rule else {
        return Ok(Settled { answer: EvidenceChecked::NoRule, settled: Vec::new() });
    };
    let gate = |commit: &Oid| land_evidence_gate(git, rule, commit);
    Ok(match land_batch_with(git, log, join, fs, refs, squash, actor, receipts, gate)? {
        Ok(Settled { answer, settled }) => Settled { answer: EvidenceChecked::Done(answer), settled },
        Err(refused) => Settled { answer: refused, settled: Vec::new() },
    })
}
