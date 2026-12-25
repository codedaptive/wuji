use crate::EvidenceEntry;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordEvidenceAnswer {
    Recorded { refname: String },
    AlreadyRecorded { refname: String },
    Differs { refname: String, standing: EvidenceEntry },
}
