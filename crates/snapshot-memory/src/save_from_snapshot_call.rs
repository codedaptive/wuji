use wuji_types::{Oid, SaveRule, SnapshotOutcome, SnapshotTarget};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveFromSnapshotCall {
    pub target: SnapshotTarget,
    pub sentence: String,
    pub built_on: Oid,
    pub snap: SnapshotOutcome,
    pub rule: SaveRule,
}
