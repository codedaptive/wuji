use crate::landing::{CommitFilesError, HookedCommitFilesCommitError};
use wuji_types::CommitPathsFailure;

impl From<CommitPathsFailure> for HookedCommitFilesCommitError {
    fn from(error: CommitPathsFailure) -> Self {
        match error {
            CommitPathsFailure::Paths(error) => HookedCommitFilesCommitError::CommitFiles(CommitFilesError::Paths(error)),
            CommitPathsFailure::HookRefused(refusal) => HookedCommitFilesCommitError::Refused(refusal),
        }
    }
}
