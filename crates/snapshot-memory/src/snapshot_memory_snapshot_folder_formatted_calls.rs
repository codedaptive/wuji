use crate::{SnapshotFolderFormattedCall, SnapshotMemory};

impl SnapshotMemory {
    pub fn snapshot_folder_formatted_calls(&self) -> Vec<SnapshotFolderFormattedCall> {
        self.snapshot_folder_formatted_calls.borrow().clone()
    }
}
