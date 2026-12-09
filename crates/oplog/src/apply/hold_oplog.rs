//! Runs one writer's work while holding the log's own lock `oplog`: takes it with a short bounded wait, logs the
//! takeover guards it removed and its takeover of a dead holder, runs the work, and releases it.
//! No unit test: it takes and releases a real lock file, runs `hostname` and the pid probe, and appends to the op
//! log; decide_oplog_wait_tests covers the wait decision. Covered by the crate's integration tests, in a throwaway
//! repository (tests/oplog/oplog_lock.rs): a recover started while another process's apply holds `oplog` waits for
//! it and leaves that apply's intent to its own writer; a live holder past the bound refuses the writer as
//! OplogError::Lock naming it, nothing written; a dead holder is taken over and the takeover logged as an intent
//! then a done record before the writer's op, and the lock file is gone after. tests/oplog/protected_step.rs: a
//! step that panics leaves the intent open and the lock released, so recover in the same process closes it.

use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::path::Path;
use std::time::{Duration, Instant};

use super::log_moveless_op::log_moveless_op;
use super::{guard_removal_op, new_op_id, takeover_op};
use crate::locks::{
    acquire_lock, decide_oplog_wait, host_name, release_lock, AcquiredLock, KillPidProbe, LockName, LockRecord,
    OplogWait,
};
use crate::store::{unix_now, OplogError};

/// How long to sleep between takes of a held `oplog`: short beside one op's ref transaction, so a writer gets the
/// lock soon after its holder lets go, and long enough that the wait does not spin on the pid probe.
const OPLOG_POLL: Duration = Duration::from_millis(20);

/// Takes `oplog` under `common` for holder key `key`, then logs each takeover guard removed while taking it (on
/// every attempt) and the takeover of a dead holder, each as an op with no moves written under the lock just won,
/// never through apply; then runs `work`, and releases the lock whatever the logging or work returned. A panic in
/// work releases the lock too and then carries on unwinding, so the panicking process does not keep `oplog` from
/// its own recover; the intent work left open stays open for that recover.
///
/// A held `oplog` is retried while decide_oplog_wait says so; past the bound, or on a refusal waiting cannot
/// clear, it returns OplogError::Lock with nothing written, the refusal carrying every guard removed on the way.
/// The logging's or work's error wins over a release error; a release error is returned only when everything
/// before it succeeded. `work` must not take a lock or call a writer that takes `oplog`.
pub(crate) fn hold_oplog<T>(
    common: &Path,
    key: &str,
    work: impl FnOnce() -> Result<T, OplogError>,
) -> Result<T, OplogError> {
    let me = LockRecord {
        pid: std::process::id(),
        host: host_name().map_err(OplogError::Lock)?,
        key: key.to_string(),
        since: unix_now(),
    };
    let (lock, mut removed) = take_oplog(common, &me)?;
    removed.extend(lock.removed_guards.iter().cloned());
    let now = unix_now();
    let mut ops = guard_removal_op(&lock.path, &lock.record, &removed, &mut new_op_id, now);
    ops.extend(takeover_op(&lock, new_op_id(), now));
    let result = catch_unwind(AssertUnwindSafe(|| {
        ops.iter()
            .try_for_each(|op| log_moveless_op(common, op))
            .and_then(|()| work())
    }));
    let released = release_lock(&lock).map_err(OplogError::Lock);
    let value = result.unwrap_or_else(|panic| resume_unwind(panic))?;
    released.map(|()| value)
}

/// Takes `oplog` for `me`, sleeping OPLOG_POLL between takes while decide_oplog_wait says Retry. On success, the
/// lock and the guards removed by the refused takes before it; on a refusal, OplogError::Lock carrying every guard
/// removed across all the takes.
fn take_oplog(common: &Path, me: &LockRecord) -> Result<(AcquiredLock, Vec<LockRecord>), OplogError> {
    let start = Instant::now();
    let mut removed = Vec::new();
    loop {
        match acquire_lock(common, &LockName::Oplog, me, &KillPidProbe) {
            Ok(lock) => return Ok((lock, removed)),
            Err(e) => {
                removed.extend(e.removed_guards().iter().cloned());
                if decide_oplog_wait(&e, start.elapsed()) == OplogWait::Refuse {
                    return Err(OplogError::Lock(e.with_removed_guards(removed)));
                }
                std::thread::sleep(OPLOG_POLL);
            }
        }
    }
}
