use crate::BatchLandAnswer;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResolvedLandAnswer {
    Batch(BatchLandAnswer),
    NotConflicted,
    OutsideConflicts { paths: Vec<PathBuf> },
}
