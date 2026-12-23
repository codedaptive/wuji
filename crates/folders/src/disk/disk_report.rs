use super::{FolderDisk, SkippedFolder};
use crate::plan::SweepEstimate;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiskReport {
    pub folders: Vec<FolderDisk>,
    pub skipped: Vec<SkippedFolder>,
    pub store_bytes: u64,
    pub refs: Vec<(String, usize)>,
    pub sweep: SweepEstimate,
}
