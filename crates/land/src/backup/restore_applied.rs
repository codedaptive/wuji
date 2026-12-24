use crate::backup::BackupError;
use wuji_types::{ApplyOutcome, OplogError};

pub(crate) fn restore_applied(outcome: Result<ApplyOutcome, OplogError>) -> Result<(), BackupError> {
    match outcome.map_err(BackupError::Oplog)? {
        ApplyOutcome::Done(_) => Ok(()),
        ApplyOutcome::Repeated(record) => Err(BackupError::OpRepeated(record)),
        ApplyOutcome::Failed(record) => Err(BackupError::OpFailed(record)),
    }
}
