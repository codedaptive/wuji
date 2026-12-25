use std::path::PathBuf;
use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WouldMergeWith {
    Clean,
    Conflicted { step: usize, commit: Oid, files: Vec<PathBuf> },
}
