use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidenceGap {
    pub commit: Oid,
    pub name: String,
}
