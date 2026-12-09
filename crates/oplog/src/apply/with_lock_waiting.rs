//! Runs one piece of work while holding a named lock, waiting for a held `folders` up to the caller's bound; the
//! lock's guard removals and takeover are logged first, under the log's own lock `oplog`.
//! No unit test: it takes and releases real lock files, sleeps between takes, runs `hostname`, and appends to the
//! op log; decide_lock_wait_tests covers the wait decision. Covered by the crate's integration tests
//! (tests/oplog/with_lock.rs), in a throwaway repository, for a lock `name`: work runs with
//! `wuji/locks/<lock_file_name(name)>` present and the file is gone after; a stale lock left by a dead pid is taken
//! over and a lock-takeover op is logged before work runs; a lock held by a live pid refuses with HeldLockError::Lock
//! and work does not run; a held `folders` is waited for and won once its holder lets go, and one held past a short
//! bound is refused; a work error is returned and the lock is still released. tests/oplog/takeover_guards.rs: a dead
//! same-host takeover guard removed during the acquire is logged as one takeover-guard-removal op, both when the
//! acquire wins the lock and when it refuses.

use std::path::Path;
use std::time::Duration;

use gitio::Git;

use super::guard_removal_ops::guard_removal_ops;
use super::log_moveless_op::log_moveless_op;
use super::{hold_oplog, new_op_id, takeover_op, HeldLockError};
use crate::locks::{acquire_waiting, host_name, lock_path, release_lock, LockName, LockRecord, PidProbe};
use crate::store::unix_now;

/// Takes the lock `name` under `common` for holder key `key`, logs each takeover guard the acquire removed as an op,
/// then a takeover of a stale holder, runs `work`, and releases the lock whatever work or the logging returned.
///
/// `folders_wait` is used for LockName::Folders only: a held `folders` is retried until `folders_wait` has passed
/// and then refused as HeldLockError::Lock with the last take's refusal (a Held one names the holder and since
/// when); zero refuses at once. `join-<zone>`, `land` and `rename` refuse at once whatever is passed. A dead holder is taken over
/// at once without waiting. The guards removed across all takes are logged.
///
/// Those ops move no ref, so `_git` is not run; they are logged together under one hold of `oplog`, taken after
/// `name` and released before work runs. The guard ops come first because those removals happened before the lock
/// was won; a failed log skips the rest of the logging and work. When the acquire refuses, its guard ops are still
/// logged and the refusal is returned as HeldLockError::Lock, unless logging them failed (taking `oplog`
/// included): then that HeldLockError::Oplog is returned, because the guard is already gone and a retry would not
/// see it to log it again. work's error comes back as HeldLockError::Work. work's (or the logging's) error wins
/// over a release error; a release error is returned only when everything before it succeeded.
pub fn with_lock_waiting<T, E>(
    _git: &Git,
    common: &Path,
    name: &LockName,
    key: &str,
    folders_wait: Duration,
    pids: &dyn PidProbe,
    work: impl FnOnce() -> Result<T, E>,
) -> Result<T, HeldLockError<E>> {
    let me = LockRecord {
        pid: std::process::id(),
        host: host_name().map_err(HeldLockError::Lock)?,
        key: key.to_string(),
        since: unix_now(),
    };
    let path = lock_path(common, name).map_err(HeldLockError::Lock)?;
    let acquired = acquire_waiting(common, name, &me, pids, folders_wait);
    let mut ops = guard_removal_ops(&acquired, &path, &me, &mut new_op_id, unix_now());
    if let Ok(lock) = &acquired {
        ops.extend(takeover_op(lock, new_op_id(), unix_now()));
    }
    let logged = if ops.is_empty() {
        Ok(())
    } else {
        hold_oplog(common, key, || ops.iter().try_for_each(|op| log_moveless_op(common, op)))
            .map_err(HeldLockError::Oplog)
    };
    let lock = match acquired {
        Ok(lock) => lock,
        Err(e) => return logged.and(Err(HeldLockError::Lock(e))),
    };
    let result = logged.and_then(|()| work().map_err(HeldLockError::Work));
    let released = release_lock(&lock).map_err(HeldLockError::Lock);
    let value = result?;
    released.map(|()| value)
}
