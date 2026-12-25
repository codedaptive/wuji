use std::path::PathBuf;
use crate::{ChangeId, Oid};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BatchLandAnswer {
    Landed { integration: Oid },
    Conflicted { files: Vec<PathBuf> },
    Busy { change_id: ChangeId },
    ZoneInBatch { zone: String, change_id: ChangeId },
}
