use super::Kept;
use crate::presence::GoneEvidence;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Removed {
    Present { kept: Option<Kept> },
    Gone { evidence: GoneEvidence, kept: Option<Kept> },
}
