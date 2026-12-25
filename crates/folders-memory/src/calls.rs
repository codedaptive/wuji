use crate::{FoldersCall, FoldersMemory};

impl FoldersMemory {
    pub fn calls(&self) -> Vec<FoldersCall> {
        self.lock().calls.clone()
    }
}
