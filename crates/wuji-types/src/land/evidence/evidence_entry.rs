use crate::EvidenceRecord;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvidenceEntry {
    Record(EvidenceRecord),
    Unreadable { name: String, refname: String, why: String },
}
