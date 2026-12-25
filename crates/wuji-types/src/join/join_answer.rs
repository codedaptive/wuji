use crate::Oid;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JoinAnswer {
    Joined { zone_ref: String, request_tip: Oid },
    FastForwarded { zone_ref: String, from: Oid, to: Oid },
    Rebased { request_ref: String, from: Oid, to: Oid, folder_tree: Option<Oid>, not_replayed: Vec<Oid> },
    Conflicted { commit: Oid, files: Vec<PathBuf>, state: PathBuf, not_replayed: Vec<Oid> },
    FilesWritten { commit: Oid, files: Vec<PathBuf>, skipped: Vec<PathBuf>, gitlinks: Vec<PathBuf> },
}
