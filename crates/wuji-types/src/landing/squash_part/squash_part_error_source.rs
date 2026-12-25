use crate::{HookedCommitSquashError, SquashPartError};

impl std::error::Error for SquashPartError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SquashPartError::Squash(HookedCommitSquashError::Squash(e)) => Some(e),
            SquashPartError::State(e) => Some(e),
            SquashPartError::Join(e) => Some(e),
            SquashPartError::Squash(HookedCommitSquashError::Refused(_) | HookedCommitSquashError::Unreadable { .. })
            | SquashPartError::OpFailed(_)
            | SquashPartError::OpRepeated(_) => None,
        }
    }
}
