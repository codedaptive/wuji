use std::path::Path;
use std::time::Duration;

use gitio::Git;

use super::guard_removal_ops::guard_removal_ops;
use super::log_moveless_op::log_moveless_op;
use super::{hold_oplog, new_op_id, takeover_op, HeldLockError, LockRequest};
use crate::locks::{acquire_waiting, current_lock_record, lock_path, release_lock, LockError, LockName, PidProbe};
use crate::store::{unix_now, OplogError};

pub fn with_lock_waiting<T, E>(
    git: &Git,
    common: &Path,
    name: &LockName,
    key: &str,
    wait: Duration,
    pids: &dyn PidProbe,
    work: impl FnOnce() -> Result<T, E>,
) -> Result<T, HeldLockError<E>> {
    with_lock_notifying(LockRequest { git, common, name, key, wait, pids }, |_| {}, work)
}

pub fn with_lock_notifying<T, E>(
    request: LockRequest<'_>,
    notify: impl FnOnce(&crate::LockRecord),
    work: impl FnOnce() -> Result<T, E>,
) -> Result<T, HeldLockError<E>> {
    let LockRequest { git: _, common, name, key, wait, pids } = request;
    let me = current_lock_record(key, pids).map_err(HeldLockError::Lock)?;
    let path = lock_path(common, name).map_err(HeldLockError::Lock)?;
    let acquired = acquire_waiting(common, name, &me, pids, wait, notify);
    let mut ops = guard_removal_ops(&acquired, &path, &me, &mut new_op_id, unix_now());
    if let Ok(lock) = &acquired {
        ops.extend(takeover_op(lock, new_op_id(), unix_now()));
    }
    let mut oplog_taken = false;
    let logged = if ops.is_empty() {
        Ok(())
    } else {
        hold_oplog(common, key, || {
            oplog_taken = true;
            ops.iter().try_for_each(|op| log_moveless_op(common, op))
        })
    };
    let lock = match acquired {
        Ok(lock) => lock,
        Err(e) => return Err(refusal(e, logged, oplog_taken)),
    };
    let result = logged.map_err(HeldLockError::Oplog).and_then(|()| work().map_err(HeldLockError::Work));
    let released = release_lock(&lock).map_err(HeldLockError::Lock);
    let value = result?;
    released.map(|()| value)
}

/// The answer to the refused take `e` given how logging its guard ops went. hold_oplog returns OplogError::Lock both
/// when `oplog` could not be taken and when releasing it failed, so `oplog_taken` (its work ran) tells them apart.
fn refusal<E>(e: LockError, logged: Result<(), OplogError>, oplog_taken: bool) -> HeldLockError<E> {
    match logged {
        Ok(()) => HeldLockError::Lock(e),
        Err(failed) if oplog_taken => HeldLockError::Oplog(failed),
        Err(failed) => {
            let oplog_guards = match &failed {
                OplogError::Lock(refused) => refused.removed_guards(),
                _ => &[],
            };
            let guards = e.removed_guards().iter().chain(oplog_guards).cloned().collect();
            HeldLockError::Lock(e.with_removed_guards(guards))
        }
    }
}
