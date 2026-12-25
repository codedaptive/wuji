use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SweepBuildOutcome {
    pub removed: Vec<PathBuf>,
    pub freed_bytes: u64,
    pub unreadable: Vec<(PathBuf, String)>,
}
