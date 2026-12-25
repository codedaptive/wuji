use std::path::PathBuf;

use crate::Oid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderLeft {
    GoneSnapshot { path: PathBuf, snapshot_ref: String, snapshot: Oid },
    Unreachable { path: PathBuf, why: String },
}
