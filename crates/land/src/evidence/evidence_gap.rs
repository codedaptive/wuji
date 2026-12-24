use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidenceGap {
    pub commit: Oid,
    pub name: String,
}
