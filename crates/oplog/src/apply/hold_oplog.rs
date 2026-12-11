//! Runs one writer's work while holding the log's own lock `oplog`: takes it with the lock's short bounded wait
//! (acquire_waiting), logs the takeover guards it removed and its takeover of a dead holder, runs the work, and
//! releases it.
//! No unit test: it takes and releases a real lock file, reads the host name, asks the pid probe, and appends to the op
//! log; decide_lock_wait_tests covers the wait decision. Covered by the crate's integration tests, in a throwaway
//! repository (tests/oplog/oplog_lock.rs): a recover started while another process's apply holds `oplog` waits for
//! it and leaves that apply's intent to its own writer; a live holder past the bound refuses the writer as
//! OplogError::Lock naming it, nothing written; (macOS only) a refused take names in its text the dead takeover
//! guard it removed, nothing written (refused_oplog_take_names_removed_guard_and_writes_nothing); a dead holder is
//! taken over and the takeover logged as an intent then a done record before the writer's op, and the lock file is
//! gone after. tests/oplog/protected_step.rs: a step that panics leaves the intent open and the lock released, so recover in the same process closes it.

use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::path::Path;
use std::time::Duration;

use super::log_moveless_op::log_moveless_op;
use super::{guard_removal_op, new_op_id, takeover_op};
use crate::locks::{acquire_waiting, host_name, release_lock, KillPidProbe, LockName, LockRecord};
use crate::store::{unix_now, OplogError};

/// Takes `oplog` under `common` for holder key `key`, then logs each takeover guard removed while taking it (on
/// every take) and the takeover of a dead holder, each as an op with no moves written under the lock just won,
/// never through apply; then runs `work`, and releases the lock whatever the logging or work returned. A panic in
/// work releases the lock too and then carries on unwinding, so the panicking process does not keep `oplog` from
/// its own recover; the intent work left open stays open for that recover.
///
/// A held `oplog` is waited for up to its own bound (decide_lock_wait; the folders bound passed is zero and
/// unused for `oplog`); past it, or on a refusal waiting cannot clear, it returns OplogError::Lock with nothing
/// written, the refusal's text naming every guard removed on the way, since a refused take cannot log them
/// (SPEC-oplog WO-oplog-5).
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
    let lock = acquire_waiting(common, &LockName::Oplog, &me, &KillPidProbe, Duration::ZERO)
        .map_err(OplogError::Lock)?;
    let now = unix_now();
    let mut ops = guard_removal_op(&lock.path, &lock.record, &lock.removed_guards, &mut new_op_id, now);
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
