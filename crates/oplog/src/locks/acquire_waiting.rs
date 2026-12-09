//! Takes a lock, waiting for a busy one up to its name's bound (decide_lock_wait) before it is refused.
//! No unit test: it takes real lock files, sleeps between takes and asks about real processes; decide_lock_wait_tests
//! covers the decision. Covered by the crate's integration tests, in a throwaway repository: tests/oplog/with_lock.rs
//! (a held `folders` is waited for and won once its holder lets go; one held past a short bound is refused naming
//! the holder) and tests/oplog/oplog_lock.rs (the `oplog` bound).

use std::path::Path;
use std::time::{Duration, Instant};

use super::{acquire_lock, decide_lock_wait, AcquiredLock, LockError, LockName, LockRecord, LockWait, PidProbe};

/// How long to sleep between takes of a busy lock: short beside the work a lock covers, so a taker gets the lock
/// soon after its holder lets go, and long enough that the wait does not spin on the pid probe.
const POLL: Duration = Duration::from_millis(20);

/// Takes lock `name` under `common` for `me`, as acquire_lock does, sleeping POLL between takes while
/// decide_lock_wait says Retry; `folders_wait` is its bound for `folders`. A dead same-host holder is taken over by
/// acquire_lock on the first take, with no wait. The takeover guards removed across all takes, in order, are on the
/// result: on the lock when a take wins (the refused takes' first, then the winning take's), on the refusal
/// otherwise, which is the last take's refusal.
pub(crate) fn acquire_waiting(
    common: &Path,
    name: &LockName,
    me: &LockRecord,
    probe: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<AcquiredLock, LockError> {
    let start = Instant::now();
    let mut removed = Vec::new();
    loop {
        match acquire_lock(common, name, me, probe) {
            Ok(mut lock) => {
                removed.append(&mut lock.removed_guards);
                lock.removed_guards = removed;
                return Ok(lock);
            }
            Err(e) => {
                removed.extend(e.removed_guards().iter().cloned());
                if decide_lock_wait(name, &e, start.elapsed(), folders_wait) == LockWait::Refuse {
                    return Err(e.with_removed_guards(removed));
                }
                std::thread::sleep(POLL);
            }
        }
    }
}
