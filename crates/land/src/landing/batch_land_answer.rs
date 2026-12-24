use std::path::PathBuf;
use wuji_types::{ChangeId, Oid};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BatchLandAnswer {
    Landed { integration: Oid },
    Conflicted { files: Vec<PathBuf> },
    Busy { change_id: ChangeId },
    ZoneInBatch { zone: String, change_id: ChangeId },
}
