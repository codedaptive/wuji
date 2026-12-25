use crate::{HookedCommitSquashError, SquashPartError};

impl From<HookedCommitSquashError> for SquashPartError {
    fn from(error: HookedCommitSquashError) -> Self {
        SquashPartError::Squash(error)
    }
}
