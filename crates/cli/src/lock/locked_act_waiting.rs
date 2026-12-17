//! Runs an act after recovery under a named lock, with the caller's join or folders bound.

use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::{recover, with_lock_notifying, HeldLockError, LockName, PidProbe};

use super::{lock_report, oplog_report};
use crate::moot::note_recovered;
use crate::report::Report;

/// Holds `name` under `common`, recording `key` as the lock holder's op key (not passed to the op log's apply),
/// waiting up to `wait` when `name` is a join or folders lock, runs oplog recover (keeping the records it
/// closed for the MOOT-aware mode, moot's note_recovered), then `act`. A lock
/// refusal is lock_report (busy, exit 4, naming the holder); recover or the op log failing is oplog_report, so the
/// op log's own lock held is busy (exit 4) like any lock; `act`'s own report comes back as it is.
#[allow(clippy::too_many_arguments)] // the lock's facts, the bound and the act, each one a distinct input
pub fn locked_act_waiting<T>(
    git: &Git,
    common: &Path,
    name: &LockName,
    key: &str,
    wait: Duration,
    pids: &dyn PidProbe,
    verb: &str,
    act: impl FnOnce() -> Result<T, Report>,
) -> Result<T, Report> {
    with_lock_notifying(git, common, name, key, wait, pids, super::waiting(name), || {
        note_recovered(&recover(git, common).map_err(|error| oplog_report(verb, &error))?);
        act()
    })
    .map_err(|error| match error {
        HeldLockError::Lock(error) => lock_report(verb, &error),
        HeldLockError::Oplog(error) => oplog_report(verb, &error),
        HeldLockError::Work(report) => report,
    })
}
