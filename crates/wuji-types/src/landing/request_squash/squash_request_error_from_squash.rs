use crate::{HookedCommitSquashError, SquashError, SquashRequestError};

impl From<SquashError> for SquashRequestError {
    fn from(error: SquashError) -> Self {
        SquashRequestError::Squash(HookedCommitSquashError::Squash(error))
    }
}
