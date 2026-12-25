use crate::{RefusedPath, SnapshotError};

#[derive(Debug)]
pub enum SaveError {
    Snapshot(SnapshotError),
    HookRefused(crate::HookedCommitRefusal),
    PathsRefused { paths: Vec<RefusedPath> },
}
