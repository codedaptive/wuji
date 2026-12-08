//! SquashPartError as a std error: its source is the wrapped squash, landing state or join error.

use crate::squash::HookedCommitSquashError;
use crate::squash_part::SquashPartError;

impl std::error::Error for SquashPartError {
    /// HookedCommitSquashError is not a std error, so its Squash arm gives the SquashError inside it, and a hook's
    /// refusal or an unreadable message, which wrap no error, give none.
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
