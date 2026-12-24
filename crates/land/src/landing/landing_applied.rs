use crate::landing::LandError;
use wuji_types::{ApplyOutcome, OplogError};

pub(crate) fn landing_applied(outcome: Result<ApplyOutcome, OplogError>) -> Result<(), LandError> {
    match outcome.map_err(LandError::Oplog)? {
        ApplyOutcome::Done(_) => Ok(()),
        ApplyOutcome::Repeated(record) => Err(LandError::OpRepeated(record)),
        ApplyOutcome::Failed(record) => Err(LandError::OpFailed(record)),
    }
}
