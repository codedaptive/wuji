//! Whether a taker refused a lock waits and tries again, or reports the refusal; the bound is per lock name.
//! decide_lock_wait_tests covers it.

use std::time::Duration;

use super::{LockError, LockName, LockWait};

/// How long a writer waits for a held `oplog` before it is refused. 10 s: the lock covers one op's records and
/// its ref transaction, one recover pass, or a teardown step's worktree removal, all far shorter, and it is
/// short enough that a stuck holder is refused promptly, naming it.
const OPLOG_WAIT_BOUND: Duration = Duration::from_secs(10);

/// Retry when the lock is busy (Held, TakeoverInProgress or Contended) and `waited` is under its name's bound;
/// Refuse once the bound is reached, and for every other refusal, which waiting cannot clear.
/// The bounds: `oplog` has its own (OPLOG_WAIT_BOUND), whatever `folders_wait` is; `folders` uses `folders_wait`,
/// the caller's, because the spec leaves the bound to the caller (zero refuses at once); `join-<zone>`, `land` and
/// `rename` are not waited for, so a busy one is refused at once.
pub(crate) fn decide_lock_wait(
    name: &LockName,
    error: &LockError,
    waited: Duration,
    folders_wait: Duration,
) -> LockWait {
    let bound = match name {
        LockName::Oplog => OPLOG_WAIT_BOUND,
        LockName::Folders => folders_wait,
        LockName::Join(_) | LockName::Land | LockName::Rename => return LockWait::Refuse,
    };
    match error {
        LockError::Held { .. } | LockError::TakeoverInProgress { .. } | LockError::Contended { .. }
            if waited < bound =>
        {
            LockWait::Retry
        }
        _ => LockWait::Refuse,
    }
}
