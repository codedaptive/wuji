use crate::{CommitPathsCall, SnapshotMemory};

impl SnapshotMemory {
    pub fn calls(&self) -> Vec<CommitPathsCall> {
        self.calls.borrow().clone()
    }
}
