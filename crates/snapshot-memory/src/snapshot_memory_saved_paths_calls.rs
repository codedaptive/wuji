use crate::{SavedPathsCall, SnapshotMemory};

impl SnapshotMemory {
    pub fn saved_paths_calls(&self) -> Vec<SavedPathsCall> {
        self.saved_paths_calls.borrow().clone()
    }
}
