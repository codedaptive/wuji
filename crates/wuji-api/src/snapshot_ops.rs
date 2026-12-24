use std::path::PathBuf;
use wuji_types::{CommitPathsFailure, CommitPathsOutcome, Oid};

pub trait SnapshotOps {
    fn commit_paths(
        &self, parent: &Oid, paths: &[PathBuf], message: &str,
    ) -> Result<CommitPathsOutcome, CommitPathsFailure>;
}
