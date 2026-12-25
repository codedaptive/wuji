use super::RemoteFailure;
use crate::release::plan::{ReleaseError, ReleaseOutcome};

impl RemoteFailure {
    pub(crate) fn outcome(self) -> Result<ReleaseOutcome, ReleaseError> {
        match self {
            RemoteFailure::Unreachable { remote } => Ok(ReleaseOutcome::RemoteUnreachable { remote }),
            RemoteFailure::Git(error) => Err(ReleaseError::Git(error)),
        }
    }
}
