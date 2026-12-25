use crate::SnapshotMemory;
use wuji_types::{SavedState, SnapshotError};

impl SnapshotMemory {
    pub fn answer_folder_saved_state(&self, answer: Result<SavedState, SnapshotError>) {
        self.folder_saved_state_answers.borrow_mut().push_back(answer);
    }
}
