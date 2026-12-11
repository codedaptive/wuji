//! Runs a verb's act under its oplog lock, after recover, waiting up to the caller's bound for a held `folders`
//! lock (SPEC-oplog, locks); every other lock refuses at once. Shell API: `ccwuji sweep` (run_sweep) calls it with
//! the context's folders_wait, and locked_act calls it with FOLDERS_WAIT_DEFAULT for the verbs that run under
//! locked_act.
//! No unit test: it takes a real lock file and runs git and the op log; lock_report_tests and oplog_report_tests
//! cover what it reports. The integration test crates/cli/tests/across_kits/snapshot_overlap_disk_sweep/guards.rs
//! covers it through `ccwuji sweep`: the folders lock held by a live pid is exit 4 naming the holder.

use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::{recover, with_lock_waiting, HeldLockError, LockName, PidProbe};

use super::{lock_report, oplog_report};
use crate::moot::note_recovered;
use crate::report::Report;

/// Holds `name` under `common`, recording `key` as the lock holder's op key (not passed to the op log's apply),
/// waiting up to `folders_wait` when `name` is the held `folders` lock, runs oplog recover (keeping the records it
/// closed for the MOOT-aware mode, moot's note_recovered), then `act`. A lock
/// refusal is lock_report (busy, exit 4, naming the holder); recover or the op log failing is oplog_report, so the
/// op log's own lock held is busy (exit 4) like any lock; `act`'s own report comes back as it is.
#[allow(clippy::too_many_arguments)] // the lock's facts, the bound and the act, each one a distinct input
pub fn locked_act_waiting<T>(
    git: &Git,
    common: &Path,
    name: &LockName,
    key: &str,
    folders_wait: Duration,
    pids: &dyn PidProbe,
    verb: &str,
    act: impl FnOnce() -> Result<T, Report>,
) -> Result<T, Report> {
    with_lock_waiting(git, common, name, key, folders_wait, pids, || {
        note_recovered(&recover(git, common).map_err(|error| oplog_report(verb, &error))?);
        act()
    })
    .map_err(|error| match error {
        HeldLockError::Lock(error) => lock_report(verb, &error),
        HeldLockError::Oplog(error) => oplog_report(verb, &error),
        HeldLockError::Work(report) => report,
    })
}
