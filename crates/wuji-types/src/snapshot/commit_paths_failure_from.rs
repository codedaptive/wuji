use crate::{CommitPathsError, CommitPathsFailure};

impl From<CommitPathsError> for CommitPathsFailure {
    fn from(error: CommitPathsError) -> Self {
        CommitPathsFailure::Paths(error)
    }
}
