use crate::{SnapshotFolderCall, SnapshotMemory};

impl SnapshotMemory {
    pub fn snapshot_folder_calls(&self) -> Vec<SnapshotFolderCall> {
        self.snapshot_folder_calls.borrow().clone()
    }
}
