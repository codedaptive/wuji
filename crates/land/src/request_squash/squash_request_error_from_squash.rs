use crate::request_squash::SquashRequestError;
use crate::squash::{HookedCommitSquashError, SquashError};

impl From<SquashError> for SquashRequestError {
    fn from(error: SquashError) -> Self {
        SquashRequestError::Squash(HookedCommitSquashError::Squash(error))
    }
}
