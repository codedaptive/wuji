use crate::SnapshotMemory;
use wuji_types::{CommitPathsFailure, CommitPathsOutcome};

impl SnapshotMemory {
    pub fn answer_commit_paths(&self, answer: Result<CommitPathsOutcome, CommitPathsFailure>) {
        self.answers.borrow_mut().push_back(answer);
    }
}
