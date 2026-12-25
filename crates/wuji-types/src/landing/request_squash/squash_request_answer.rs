use crate::{ChangeId, Oid, SquashAnswer};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SquashRequestAnswer {
    Squashed(SquashAnswer),
    MergeInRequest { commit: Oid },
    ReplayConflicted { commit: Oid, files: Vec<PathBuf> },
    Landing { commit: Oid, change_id: ChangeId },
}
