use crate::snapshot::Snapshot;
use std::path::PathBuf;
use wuji_api::{GitFolder, GitObjects, GitRepo, SnapshotOps};
use wuji_types::{CommitPathsFailure, CommitPathsOutcome, Oid};

impl<G> SnapshotOps for Snapshot<'_, G>
where
    G: GitRepo + GitFolder + GitObjects + ?Sized,
{
    fn commit_paths(
        &self, parent: &Oid, paths: &[PathBuf], message: &str,
    ) -> Result<CommitPathsOutcome, CommitPathsFailure> {
        crate::commit_paths::commit_paths(self.git, self.fs, parent, paths, message)
    }
}
