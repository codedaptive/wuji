use crate::request_squash::SquashRequestError;
use crate::squash::HookedCommitSquashError;

impl std::error::Error for SquashRequestError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SquashRequestError::Squash(HookedCommitSquashError::Squash(e)) => Some(e),
            SquashRequestError::State(e) => Some(e),
            SquashRequestError::Join(e) => Some(e),
            SquashRequestError::Squash(
                HookedCommitSquashError::Refused(_) | HookedCommitSquashError::Unreadable { .. },
            )
            | SquashRequestError::OpFailed(_)
            | SquashRequestError::OpRepeated(_) => None,
        }
    }
}
