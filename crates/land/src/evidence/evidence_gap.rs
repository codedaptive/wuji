//! EvidenceGap: one item the rule asks for that a commit does not hold. A bare type; tests/evidence_zit
//! (recording.rs) exercises it through missing_evidence.

use gitio::Oid;

/// `commit` holds the item `name` (as written in the rule) by no readable record: none of its `|`-joined names has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidenceGap {
    pub commit: Oid,
    pub name: String,
}
