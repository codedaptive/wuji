use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoneEvidence {
    pub record_volume: u64,
    pub ancestor: PathBuf,
    pub ancestor_volume: u64,
}
