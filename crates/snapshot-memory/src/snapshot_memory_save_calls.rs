use crate::{SaveCall, SnapshotMemory};

impl SnapshotMemory {
    pub fn save_calls(&self) -> Vec<SaveCall> {
        self.save_calls.borrow().clone()
    }
}
