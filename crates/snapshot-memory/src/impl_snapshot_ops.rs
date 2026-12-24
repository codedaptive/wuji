use crate::{CommitPathsCall, SnapshotMemory};
use std::path::PathBuf;
use wuji_api::SnapshotOps;
use wuji_types::{outside_path, CommitPathsFailure, CommitPathsOutcome, Oid};

impl SnapshotOps for SnapshotMemory {
    fn commit_paths(
        &self, parent: &Oid, paths: &[PathBuf], message: &str,
    ) -> Result<CommitPathsOutcome, CommitPathsFailure> {
        self.calls.borrow_mut().push(CommitPathsCall {
            parent: parent.clone(),
            paths: paths.to_vec(),
            message: message.to_string(),
        });
        if let Some(error) = paths.iter().find_map(|path| outside_path(path)) {
            return Err(CommitPathsFailure::Paths(error));
        }
        if paths.is_empty() {
            return Ok(CommitPathsOutcome::Same);
        }
        self.answers
            .borrow_mut()
            .pop_front()
            .unwrap_or_else(|| panic!("SnapshotMemory::commit_paths has no answer left"))
    }
}
