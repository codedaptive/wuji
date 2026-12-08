//! record_squash_part: applies the `land-squash-part` op.
//! No unit test: it runs the op log. Covered by tests/squash_part_zit/reorder_cases.rs
//! (without_middle_reorders_records_and_publishes_only_the_taken_work reads its one done record).

use crate::squash::SquashError;
use crate::squash_part::SquashPartError;
use gitio::Git;
use oplog::{apply, ApplyOutcome, Op};

/// Applies `op` through the op log. Done is success; Repeated is OpRepeated and Failed is OpFailed, each with its
/// record; a git failure reading the common dir is SquashError::Git and an apply error SquashError::Oplog, as Squash.
pub(crate) fn record_squash_part(git: &Git, op: &Op) -> Result<(), SquashPartError> {
    let common = git.common_dir().map_err(SquashError::Git)?;
    match apply(git, &common, op).map_err(SquashError::Oplog)? {
        ApplyOutcome::Done(_) => Ok(()),
        ApplyOutcome::Repeated(record) => Err(SquashPartError::OpRepeated(record)),
        ApplyOutcome::Failed(record) => Err(SquashPartError::OpFailed(record)),
    }
}
