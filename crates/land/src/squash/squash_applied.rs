use crate::squash::SquashError;
use wuji_types::{ApplyOutcome, OplogError};

pub(crate) fn squash_applied(outcome: Result<ApplyOutcome, OplogError>) -> Result<(), SquashError> {
    match outcome.map_err(SquashError::Oplog)? {
        ApplyOutcome::Done(_) => Ok(()),
        ApplyOutcome::Repeated(record) => Err(SquashError::OpRepeated(record)),
        ApplyOutcome::Failed(record) => Err(SquashError::OpFailed(record)),
    }
}
