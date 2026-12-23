use crate::{RefusedPath, SnapshotError};

#[derive(Debug)]
pub enum SaveError {
    Snapshot(SnapshotError),
    HookRefused(wuji_types::HookedCommitRefusal),
    PathsRefused { paths: Vec<RefusedPath> },
}
