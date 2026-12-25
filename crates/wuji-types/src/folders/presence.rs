use super::GoneEvidence;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Presence {
    Present,
    Gone { evidence: GoneEvidence },
    Unreachable { why: String },
}
