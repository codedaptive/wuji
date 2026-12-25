use crate::{HookedCommitSquashError, SquashError, SquashRequestError};

impl From<HookedCommitSquashError> for SquashRequestError {
    fn from(error: HookedCommitSquashError) -> Self {
        match error {
            HookedCommitSquashError::Squash(SquashError::OpRepeated(record)) => SquashRequestError::OpRepeated(record),
            HookedCommitSquashError::Squash(SquashError::OpFailed(record)) => SquashRequestError::OpFailed(record),
            other => SquashRequestError::Squash(other),
        }
    }
}
