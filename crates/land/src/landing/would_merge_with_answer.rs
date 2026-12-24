use std::path::PathBuf;
use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WouldMergeWith {
    Clean,
    Conflicted { step: usize, commit: Oid, files: Vec<PathBuf> },
}
