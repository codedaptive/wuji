use crate::Oid;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MergeTreeOutcome {
    Clean(Oid),
    Conflicted { tree: Oid, files: Vec<PathBuf> },
}
