use crate::presence::GoneEvidence;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkipKind {
    Gone { evidence: GoneEvidence },
    Unreachable { why: String },
    Unreadable { why: String },
}
