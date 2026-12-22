use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::{recover, with_lock_notifying, HeldLockError, LockName, LockRequest, PidProbe};

use super::{lock_report, oplog_report};
use crate::moot::note_recovered;
use crate::report::Report;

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
    with_lock_notifying(LockRequest { git, common, name, key, wait, pids }, super::waiting(name), || {
        note_recovered(&recover(git, common).map_err(|error| oplog_report(verb, &error))?);
        act()
    })
    .map_err(|error| match error {
        HeldLockError::Lock(error) => lock_report(verb, &error),
        HeldLockError::Oplog(error) => oplog_report(verb, &error),
        HeldLockError::Work(report) => report,
    })
}
