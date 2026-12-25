use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderRefusal {
    InTheWay(Vec<PathBuf>),
    Unmerged(Vec<PathBuf>),
    NoZoneCommit,
}
