//! Whether a writer refused the `oplog` lock waits and tries again, or reports the refusal.
//! decide_oplog_wait_tests covers it.

use std::time::Duration;

use super::{LockError, OplogWait};

/// How long a writer waits for a held `oplog` before it is refused. 10 s: the lock covers one op's records and
/// its ref transaction, one recover pass, or a teardown step's worktree removal, all far shorter, and it is
/// short enough that a stuck holder is refused promptly, naming it.
pub(crate) const OPLOG_WAIT_BOUND: Duration = Duration::from_secs(10);

/// Retry when the lock is busy (Held, TakeoverInProgress or Contended) and `waited` is under OPLOG_WAIT_BOUND;
/// Refuse once the bound is reached, and for every other refusal, which waiting cannot clear.
pub(crate) fn decide_oplog_wait(error: &LockError, waited: Duration) -> OplogWait {
    match error {
        LockError::Held { .. } | LockError::TakeoverInProgress { .. } | LockError::Contended { .. }
            if waited < OPLOG_WAIT_BOUND =>
        {
            OplogWait::Retry
        }
        _ => OplogWait::Refuse,
    }
}
