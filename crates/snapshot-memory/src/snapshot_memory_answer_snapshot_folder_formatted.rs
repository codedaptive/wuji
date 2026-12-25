use crate::SnapshotMemory;
use wuji_types::{SnapshotError, SnapshotOutcome};

impl SnapshotMemory {
    pub fn answer_snapshot_folder_formatted(&self, answer: Result<SnapshotOutcome, SnapshotError>) {
        self.snapshot_folder_formatted_answers.borrow_mut().push_back(answer);
    }
}
