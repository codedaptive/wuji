use crate::SnapshotMemory;
use wuji_types::{SaveError, SavedWithSnapshot};

impl SnapshotMemory {
    pub fn answer_save_from_snapshot(&self, answer: Result<SavedWithSnapshot, SaveError>) {
        self.save_from_snapshot_answers.borrow_mut().push_back(answer);
    }
}
