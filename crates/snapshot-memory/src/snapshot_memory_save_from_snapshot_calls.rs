use crate::{SaveFromSnapshotCall, SnapshotMemory};

impl SnapshotMemory {
    pub fn save_from_snapshot_calls(&self) -> Vec<SaveFromSnapshotCall> {
        self.save_from_snapshot_calls.borrow().clone()
    }
}
