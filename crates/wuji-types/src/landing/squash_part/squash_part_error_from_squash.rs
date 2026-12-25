use crate::{HookedCommitSquashError, SquashError, SquashPartError};

impl From<SquashError> for SquashPartError {
    fn from(error: SquashError) -> Self {
        SquashPartError::Squash(HookedCommitSquashError::Squash(error))
    }
}
