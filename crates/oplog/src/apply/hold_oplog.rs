use wuji_api::OplogStore;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::time::Duration;

use super::log_moveless_op::log_moveless_op;
use super::{guard_removal_op, new_op_id_in, takeover_op};
use wuji_types::{LockName, OplogError};
use crate::locks::{acquire_waiting, current_lock_record, release_lock_in};
use crate::store::unix_seconds;

pub(crate) fn hold_oplog<T>(
    store: OplogStore<'_>,
    key: &str,
    work: impl FnOnce() -> Result<T, OplogError>,
) -> Result<T, OplogError> {
    let me = current_lock_record(store, key).map_err(OplogError::Lock)?;
    let lock = acquire_waiting(store, &LockName::Oplog, &me, Duration::ZERO, |_| {})
        .map_err(OplogError::Lock)?;
    let now = unix_seconds(store);
    let mut ops = guard_removal_op(&lock.path, &lock.record, &lock.removed_guards, &mut || new_op_id_in(store), now);
    ops.extend(takeover_op(&lock, new_op_id_in(store), now));
    let result = catch_unwind(AssertUnwindSafe(|| {
        ops.iter()
            .try_for_each(|op| log_moveless_op(store, op))
            .and_then(|()| work())
    }));
    let released = release_lock_in(store, &lock).map_err(OplogError::Lock);
    let value = result.unwrap_or_else(|panic| resume_unwind(panic))?;
    released.map(|()| value)
}
