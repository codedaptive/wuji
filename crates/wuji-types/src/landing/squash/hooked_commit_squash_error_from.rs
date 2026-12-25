use crate::{HookedCommitSquashError, SquashError};

impl From<SquashError> for HookedCommitSquashError {
    fn from(error: SquashError) -> Self {
        HookedCommitSquashError::Squash(error)
    }
}
