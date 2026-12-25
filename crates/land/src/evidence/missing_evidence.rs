use crate::evidence::{evidence_for, missing_names};
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{EvidenceGap, EvidenceRule, EvidenceStage, GitError, Oid};

pub fn missing_evidence<G: ?Sized + GitObjects + GitRefs>(
    git: &G,
    rule: &EvidenceRule,
    stage: EvidenceStage,
    commits: &[Oid],
) -> Result<Vec<EvidenceGap>, GitError> {
    let names = match stage {
        EvidenceStage::Land => &rule.land,
        EvidenceStage::Publish => &rule.publish,
    };
    let mut gaps = Vec::new();
    for commit in commits {
        let entries = evidence_for(git, commit)?;
        gaps.extend(
            missing_names(names, &entries).into_iter().map(|name| EvidenceGap { commit: commit.clone(), name }),
        );
    }
    Ok(gaps)
}
