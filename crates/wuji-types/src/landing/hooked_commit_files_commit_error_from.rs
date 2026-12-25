use crate::{CommitFilesError, HookedCommitFilesCommitError};

impl From<CommitFilesError> for HookedCommitFilesCommitError {
    fn from(error: CommitFilesError) -> Self {
        HookedCommitFilesCommitError::CommitFiles(error)
    }
}
