use wuji_types::{EvidenceGap, Oid};

pub(crate) fn first_evidence_gap(gaps: Vec<EvidenceGap>) -> Option<(Oid, Vec<String>)> {
    let commit = gaps.first()?.commit.clone();
    let names = gaps.into_iter().filter(|gap| gap.commit == commit).map(|gap| gap.name).collect();
    Some((commit, names))
}
