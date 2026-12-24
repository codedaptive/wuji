use crate::squash::SquashAnswer;
use std::path::PathBuf;
use wuji_types::{ChangeId, Oid};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SquashRequestAnswer {
    Squashed(SquashAnswer),
    MergeInRequest { commit: Oid },
    ReplayConflicted { commit: Oid, files: Vec<PathBuf> },
    Landing { commit: Oid, change_id: ChangeId },
}
