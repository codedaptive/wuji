use crate::SnapshotMemory;
use wuji_types::{SaveError, SaveOutcome};

impl SnapshotMemory {
    pub fn answer_save(&self, answer: Result<SaveOutcome, SaveError>) {
        self.save_answers.borrow_mut().push_back(answer);
    }
}
