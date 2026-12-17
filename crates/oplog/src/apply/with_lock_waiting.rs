//! Runs one piece of work while holding a named lock, waiting for a held join or folders lock up to the caller's bound; the
//! lock's guard removals and takeover are logged first, under the log's own lock `oplog`.
//! No unit test: it takes and releases real lock files, sleeps between takes, reads the host name, and appends to the
//! op log; decide_lock_wait_tests covers the wait decision. Covered by the crate's integration tests
//! (tests/oplog/with_lock.rs), in a throwaway repository, for a lock `name`: work runs with
//! `wuji/locks/<lock_file_name(name)>` present and the file is gone after; a stale lock left by a dead pid is taken
//! over and a lock-takeover op is logged before work runs; a lock held by a live pid refuses with HeldLockError::Lock
//! and work does not run; a held join or folders lock is waited for and won once its holder lets go, and one held past a short
//! bound is refused; a work error is returned and the lock is still released. tests/oplog/takeover_guards.rs: a dead
//! same-host takeover guard removed during the acquire is logged as one takeover-guard-removal op, both when the
//! acquire wins the lock and when it refuses. tests/oplog/with_lock.rs also: a refused take whose guard cannot be
//! logged because a live holder has `oplog` answers HeldLockError::Lock naming that guard, nothing written
//! (refused_take_whose_guards_cannot_be_logged_answers_the_lock_refusal_naming_them); (macOS only) its refusal names
//! its own guards before those the refused `oplog` take removed
//! (refused_take_names_its_own_guards_then_those_the_refused_oplog_take_removed).

use std::path::Path;
use std::time::Duration;

use gitio::Git;

use super::guard_removal_ops::guard_removal_ops;
use super::log_moveless_op::log_moveless_op;
use super::{hold_oplog, new_op_id, takeover_op, HeldLockError};
use crate::locks::{acquire_waiting, current_lock_record, lock_path, release_lock, LockError, LockName, PidProbe};
use crate::store::{unix_now, OplogError};

/// Takes the lock `name` under `common` for holder key `key`, logs each takeover guard the acquire removed as an op,
/// then a takeover of a stale holder, runs `work`, and releases the lock whatever work or the logging returned.
///
/// `wait` is used for LockName::Folders and LockName::Join: a held join or folders lock is retried until `wait` has passed
/// and then refused as HeldLockError::Lock with the last take's refusal (a Held one names the holder and since
/// when); zero refuses at once. `land` and `rename` refuse at once whatever is passed. A dead holder is taken over
/// at once without waiting. The guards removed across all takes are logged.
///
/// Those ops move no ref, so `_git` is not run; they are logged together under one hold of `oplog`, taken after
/// `name` and released before work runs. The guard ops come first because those removals happened before the lock
/// was won; a failed log skips the rest of the logging and work. When the acquire refuses, its guard ops are still
/// logged and the refusal is returned as HeldLockError::Lock. When `oplog` cannot be taken to log them, the answer
/// is still HeldLockError::Lock, nothing written, its removed_guards this take's then those the refused `oplog` take
/// removed (SPEC-oplog WO-oplog-5). When logging fails after `oplog` was taken, that HeldLockError::Oplog is
/// returned, because the guard is already gone and a retry would not see it to log it again. work's error comes
/// back as HeldLockError::Work. work's (or the logging's) error wins over a release error; a release error is
/// returned only when everything before it succeeded.
pub fn with_lock_waiting<T, E>(
    git: &Git,
    common: &Path,
    name: &LockName,
    key: &str,
    wait: Duration,
    pids: &dyn PidProbe,
    work: impl FnOnce() -> Result<T, E>,
) -> Result<T, HeldLockError<E>> {
    with_lock_notifying(git, common, name, key, wait, pids, |_| {}, work)
}

/// Like with_lock_waiting, notifying the caller once, before sleeping for a known holder.
#[allow(clippy::too_many_arguments)]
pub fn with_lock_notifying<T, E>(
    _git: &Git,
    common: &Path,
    name: &LockName,
    key: &str,
    wait: Duration,
    pids: &dyn PidProbe,
    notify: impl FnOnce(&crate::LockRecord),
    work: impl FnOnce() -> Result<T, E>,
) -> Result<T, HeldLockError<E>> {
    let me = current_lock_record(key).map_err(HeldLockError::Lock)?;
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
