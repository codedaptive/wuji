use crate::evidence::missing_evidence;
use crate::landing::{first_evidence_gap, PublishGate};
use std::ops::ControlFlow;
use std::slice::from_ref;
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{CheckedPublish, EvidenceRule, EvidenceStage, Oid, PublishError, PublishOutcome};

pub(crate) fn evidence_gate<G: ?Sized + GitObjects + GitRefs>(
    git: &G,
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
