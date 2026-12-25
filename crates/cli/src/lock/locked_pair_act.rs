use std::path::Path;

use gitio::Git;
use oplog::{with_lock, KillPidProbe};
use wuji_types::{HeldLockError, LockName};

use super::{lock_report, oplog_report};
use super::locked_act_waiting;
use crate::report::Report;

#[allow(clippy::too_many_arguments)] // locked_act's seven inputs plus the second lock, each a distinct input
pub fn locked_pair_act<T>(
    git: &Git,
    common: &Path,
    first: &LockName,
    second: &LockName,
    key: &str,
    wait: std::time::Duration,
    verb: &str,
    act: impl FnOnce() -> Result<T, Report>,
) -> Result<T, Report> {
    with_lock(git, common, first, key, &KillPidProbe, || {
        locked_act_waiting(git, common, second, key, wait, &KillPidProbe, verb, None, act)
    })
    .map_err(|error| held_report(verb, error))
}

/// The report for one with_lock's error: the lock's refusal, the op log's (oplog_report), or the work's own report.
fn held_report(verb: &str, error: HeldLockError<Report>) -> Report {
    match error {
        HeldLockError::Lock(error) => lock_report(verb, &error),
        HeldLockError::Oplog(error) => oplog_report(verb, &error),
        HeldLockError::Work(report) => report,
    }
}
