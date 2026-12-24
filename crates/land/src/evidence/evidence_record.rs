use crate::evidence::EvidenceAttachment;
use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidenceRecord {
    pub name: String,
    pub commit: Oid,
    pub tree: Oid,
    pub actor: String,
    pub time: String,
    pub detail: String,
    pub file: Option<EvidenceAttachment>,
}
