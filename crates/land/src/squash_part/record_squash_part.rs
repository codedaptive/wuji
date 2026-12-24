use crate::squash::SquashError;
use crate::squash_part::SquashPartError;
use wuji_api::LogOps;
use wuji_types::{ApplyOutcome, Op};

pub(crate) fn record_squash_part<L: ?Sized + LogOps>(log: &L, op: &Op) -> Result<(), SquashPartError> {
    match log.apply(op).map_err(SquashError::Oplog)? {
        ApplyOutcome::Done(_) => Ok(()),
        ApplyOutcome::Repeated(record) => Err(SquashPartError::OpRepeated(record)),
        ApplyOutcome::Failed(record) => Err(SquashPartError::OpFailed(record)),
    }
}
