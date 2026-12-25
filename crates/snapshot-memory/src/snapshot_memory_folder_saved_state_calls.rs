use crate::{FolderSavedStateCall, SnapshotMemory};

impl SnapshotMemory {
    pub fn folder_saved_state_calls(&self) -> Vec<FolderSavedStateCall> {
        self.folder_saved_state_calls.borrow().clone()
    }
}
