use crate::squash::{Squash, SquashAnswer};
use std::path::PathBuf;
use wuji_types::{ChangeId, Oid};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SquashPartAnswer {
    Squashed(SquashAnswer),
    Reordered { squash: Squash, zone_old: Oid, zone_new: Oid },
    NotJoined { request: String },
    NoSquashOut,
    Landing { commit: Oid, change_id: ChangeId },
    SourceNotInZone { squash_of: Oid },
    MergeInZone { commit: Oid },
    ReorderConflicted { commit: Oid, request: Option<String>, files: Vec<PathBuf> },
    ReorderMismatch { expected: Oid, found: Oid },
}
