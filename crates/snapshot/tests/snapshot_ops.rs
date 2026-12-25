// codechi:test zit
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use snapshot::Snapshot;
use std::path::PathBuf;
use std::sync::Arc;
use system_memory::Memory;
use wuji_api::contract::SnapshotOwner;
use wuji_api::SnapshotOps;
use wuji_types::{
    CommitPathsFailure, CommitPathsOutcome, Formatter, Oid, SaveError, SaveOutcome, SaveRule, SavedPath, SavedState,
    SavedWithSnapshot, SnapshotError, SnapshotOutcome, SnapshotTarget,
};

struct Owner {
    git: GitMemory,
    files: Arc<Memory>,
}

struct Held<'a> {
    git: &'a GitMemory,
    files: &'a Memory,
    log: LogMemory<'a, GitMemory>,
}

impl SnapshotOps for Held<'_> {
    fn commit_paths(
        &self, parent: &Oid, paths: &[PathBuf], message: &str,
    ) -> Result<CommitPathsOutcome, CommitPathsFailure> {
        Snapshot::new(self.git, &self.log, self.files, self.files).commit_paths(parent, paths, message)
    }

    fn save(
        &self, target: &SnapshotTarget, sentence: &str, extra_folders: &[String], size_cap: u64, rule: &SaveRule,
    ) -> Result<SaveOutcome, SaveError> {
        Snapshot::new(self.git, &self.log, self.files, self.files)
            .save(target, sentence, extra_folders, size_cap, rule)
    }

    fn save_from_snapshot(
        &self, target: &SnapshotTarget, sentence: &str, built_on: &Oid, snap: SnapshotOutcome, rule: &SaveRule,
    ) -> Result<SavedWithSnapshot, SaveError> {
        Snapshot::new(self.git, &self.log, self.files, self.files)
            .save_from_snapshot(target, sentence, built_on, snap, rule)
    }

    fn snapshot_folder(
        &self, target: &SnapshotTarget, extra_folders: &[String], size_cap: u64,
    ) -> Result<SnapshotOutcome, SnapshotError> {
        Snapshot::new(self.git, &self.log, self.files, self.files).snapshot_folder(target, extra_folders, size_cap)
    }

    fn snapshot_folder_formatted(
        &self, target: &SnapshotTarget, extra_folders: &[String], size_cap: u64, formatter: Option<&Formatter>,
    ) -> Result<SnapshotOutcome, SnapshotError> {
        Snapshot::new(self.git, &self.log, self.files, self.files)
            .snapshot_folder_formatted(target, extra_folders, size_cap, formatter)
    }

    fn folder_saved_state(
        &self, target: &SnapshotTarget, extra_folders: &[String], size_cap: u64,
    ) -> Result<SavedState, SnapshotError> {
        Snapshot::new(self.git, &self.log, self.files, self.files).folder_saved_state(target, extra_folders, size_cap)
    }

    fn saved_paths(&self, head_tree: &Oid, tree: &Oid) -> Result<Vec<SavedPath>, SnapshotError> {
        Snapshot::new(self.git, &self.log, self.files, self.files).saved_paths(head_tree, tree)
    }
}

impl SnapshotOwner for Owner {
    type Snapshot<'a> = Held<'a>;

    fn snapshot(&self) -> Self::Snapshot<'_> {
        Held { git: &self.git, files: &self.files, log: LogMemory::new(&self.git) }
    }
}

fn fresh() -> Owner {
    let files = Arc::new(Memory::new());
    let top = if cfg!(windows) { r"C:\repo" } else { "/repo" };
    Owner { git: GitMemory::new(top).with_files(files.clone()), files }
}

fn git(owner: &Owner) -> &GitMemory {
    &owner.git
}

wuji_api::contract_cases!(snapshot_ops, fresh, git);
