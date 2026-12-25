use std::path::PathBuf;
use wuji_types::{
    CommitPathsFailure, CommitPathsOutcome, Formatter, Oid, SaveError, SaveOutcome, SaveRule, SavedPath, SavedState,
    SavedWithSnapshot, SnapshotError, SnapshotOutcome, SnapshotTarget,
};

pub trait SnapshotOps {
    fn commit_paths(
        &self, parent: &Oid, paths: &[PathBuf], message: &str,
    ) -> Result<CommitPathsOutcome, CommitPathsFailure>;
    fn save(
        &self, target: &SnapshotTarget, sentence: &str, extra_folders: &[String], size_cap: u64, rule: &SaveRule,
    ) -> Result<SaveOutcome, SaveError>;
    fn save_from_snapshot(
        &self, target: &SnapshotTarget, sentence: &str, built_on: &Oid, snap: SnapshotOutcome, rule: &SaveRule,
    ) -> Result<SavedWithSnapshot, SaveError>;
    fn snapshot_folder(
        &self, target: &SnapshotTarget, extra_folders: &[String], size_cap: u64,
    ) -> Result<SnapshotOutcome, SnapshotError>;
    fn snapshot_folder_formatted(
        &self, target: &SnapshotTarget, extra_folders: &[String], size_cap: u64, formatter: Option<&Formatter>,
    ) -> Result<SnapshotOutcome, SnapshotError>;
    fn folder_saved_state(
        &self, target: &SnapshotTarget, extra_folders: &[String], size_cap: u64,
    ) -> Result<SavedState, SnapshotError>;
    fn saved_paths(&self, head_tree: &Oid, tree: &Oid) -> Result<Vec<SavedPath>, SnapshotError>;
}
