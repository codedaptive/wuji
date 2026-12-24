use crate::evidence::{missing_evidence, EvidenceChecked, EvidenceRule, EvidenceStage};
use crate::landing::{first_evidence_gap, LandError};
use std::ops::ControlFlow;
use wuji_api::{GitObjects, GitRefs};
use wuji_types::Oid;

pub(crate) fn land_evidence_gate<A, G: ?Sized + GitObjects + GitRefs>(
    git: &G,
    rule: &EvidenceRule,
    commit: &Oid,
) -> Result<ControlFlow<EvidenceChecked<A>>, LandError> {
    let gaps = missing_evidence(git, rule, EvidenceStage::Land, std::slice::from_ref(commit));
    Ok(match first_evidence_gap(gaps.map_err(LandError::Git)?) {
        Some((commit, names)) => ControlFlow::Break(EvidenceChecked::EvidenceMissing { commit, names }),
        None => ControlFlow::Continue(()),
    })
}
