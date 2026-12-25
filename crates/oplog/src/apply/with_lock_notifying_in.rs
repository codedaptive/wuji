use wuji_api::OplogStore;
use super::guard_removal_ops::guard_removal_ops;
use super::log_moveless_op::log_moveless_op;
use wuji_types::{HeldLockError, LockError, OplogError};
use super::{hold_oplog, new_op_id_in, takeover_op};
use crate::locks::{acquire_waiting, current_lock_record, lock_path_in, release_lock_in};
use crate::store::unix_seconds;

pub fn with_lock_notifying_in<T, E>(
    store: OplogStore<'_>,
    name: &wuji_types::LockName,
    key: &str,
    wait: std::time::Duration,
    notify: impl FnOnce(&wuji_types::LockRecord),
    work: impl FnOnce() -> Result<T, E>,
) -> Result<T, HeldLockError<E>> {
    let me = current_lock_record(store, key).map_err(HeldLockError::Lock)?;
    let path = lock_path_in(store, name).map_err(HeldLockError::Lock)?;
    let acquired = acquire_waiting(store, name, &me, wait, notify);
    let mut ops = guard_removal_ops(&acquired, &path, &me, &mut || new_op_id_in(store), unix_seconds(store));
    if let Ok(lock) = &acquired {
        ops.extend(takeover_op(lock, new_op_id_in(store), unix_seconds(store)));
    }
    let mut oplog_taken = false;
    let logged = if ops.is_empty() {
        Ok(())
    } else {
        hold_oplog(store, key, || {
            oplog_taken = true;
            ops.iter().try_for_each(|op| log_moveless_op(store, op))
        })
    };
    let lock = match acquired {
        Ok(lock) => lock,
        Err(e) => return Err(refusal(e, logged, oplog_taken)),
    };
    let result = logged.map_err(HeldLockError::Oplog).and_then(|()| work().map_err(HeldLockError::Work));
    let released = release_lock_in(store, &lock).map_err(HeldLockError::Lock);
    let value = result?;
    released.map(|()| value)
}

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
