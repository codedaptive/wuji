use crate::snapshot::Snapshot;
use std::path::PathBuf;
use wuji_api::{GitFolder, GitHistory, GitObjects, GitRefs, GitRepo, LogOps, Runner, SnapshotOps};
use wuji_types::{
    CommitPathsFailure, CommitPathsOutcome, Formatter, Oid, SaveError, SaveOutcome, SaveRule, SavedPath, SavedState,
    SavedWithSnapshot, SnapshotError, SnapshotOutcome, SnapshotTarget,
};

impl<G, L, R> SnapshotOps for Snapshot<'_, G, L, R>
where
    G: GitRepo + GitObjects + GitHistory + GitFolder + GitRefs + ?Sized,
    L: LogOps + ?Sized,
    R: Runner + ?Sized,
{
    fn commit_paths(
        &self, parent: &Oid, paths: &[PathBuf], message: &str,
    ) -> Result<CommitPathsOutcome, CommitPathsFailure> {
        crate::commit_paths::commit_paths(self.git, self.fs, parent, paths, message)
    }

    fn save(
        &self, target: &SnapshotTarget, sentence: &str, extra_folders: &[String], size_cap: u64, rule: &SaveRule,
    ) -> Result<SaveOutcome, SaveError> {
        crate::save::save(self.git, self.log, self.fs, target, sentence, extra_folders, size_cap, rule)
    }

    fn save_from_snapshot(
        &self, target: &SnapshotTarget, sentence: &str, built_on: &Oid, snap: SnapshotOutcome, rule: &SaveRule,
    ) -> Result<SavedWithSnapshot, SaveError> {
        crate::save_from_snapshot::save_from_snapshot(self.git, self.log, target, sentence, built_on, snap, rule)
    }

    fn snapshot_folder(
        &self, target: &SnapshotTarget, extra_folders: &[String], size_cap: u64,
    ) -> Result<SnapshotOutcome, SnapshotError> {
        crate::snapshot_folder::snapshot_folder(self.git, self.log, self.fs, target, extra_folders, size_cap)
    }

    fn snapshot_folder_formatted(
        &self, target: &SnapshotTarget, extra_folders: &[String], size_cap: u64, formatter: Option<&Formatter>,
    ) -> Result<SnapshotOutcome, SnapshotError> {
        crate::snapshot_folder_formatted::snapshot_folder_formatted(
            self.git, self.log, self.fs, self.runner, target, extra_folders, size_cap, formatter,
        )
    }

    fn folder_saved_state(
        &self, target: &SnapshotTarget, extra_folders: &[String], size_cap: u64,
    ) -> Result<SavedState, SnapshotError> {
        crate::folder_saved_state::folder_saved_state(self.git, self.fs, target, extra_folders, size_cap)
    }

    fn saved_paths(&self, head_tree: &Oid, tree: &Oid) -> Result<Vec<SavedPath>, SnapshotError> {
        crate::saved_paths::saved_paths(self.git, head_tree, tree)
    }
}
