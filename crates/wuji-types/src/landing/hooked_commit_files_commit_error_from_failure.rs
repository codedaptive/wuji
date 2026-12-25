use crate::{CommitFilesError, CommitPathsFailure, HookedCommitFilesCommitError};

impl From<CommitPathsFailure> for HookedCommitFilesCommitError {
    fn from(error: CommitPathsFailure) -> Self {
        match error {
            CommitPathsFailure::Paths(error) => HookedCommitFilesCommitError::CommitFiles(CommitFilesError::Paths(error)),
            CommitPathsFailure::HookRefused(refusal) => HookedCommitFilesCommitError::Refused(refusal),
        }
    }
}
