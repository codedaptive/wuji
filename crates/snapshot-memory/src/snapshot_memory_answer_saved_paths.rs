use crate::SnapshotMemory;
use wuji_types::{SavedPath, SnapshotError};

impl SnapshotMemory {
    pub fn answer_saved_paths(&self, answer: Result<Vec<SavedPath>, SnapshotError>) {
        self.saved_paths_answers.borrow_mut().push_back(answer);
    }
}
