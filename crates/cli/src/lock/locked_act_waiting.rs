use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::{recover, with_lock_notifying, LockRequest, PidProbe};
use wuji_types::{HeldLockError, LockName};

use super::{busy_lock_report, lock_report, oplog_report};
use crate::moot::note_recovered;
use crate::report::Report;

#[allow(clippy::too_many_arguments)]
pub fn locked_act_waiting<T>(
    git: &Git,
    common: &Path,
    name: &LockName,
    key: &str,
    wait: Duration,
    pids: &dyn PidProbe,
    verb: &str,
    scope: Option<&str>,
    act: impl FnOnce() -> Result<T, Report>,
) -> Result<T, Report> {
    with_lock_notifying(LockRequest { common, name, key, wait, pids }, super::waiting(name), || {
        note_recovered(&recover(git, common).map_err(|error| oplog_report(verb, &error))?);
        act()
    })
    .map_err(|error| match error {
        HeldLockError::Lock(error) => match scope {
            Some(scope) => busy_lock_report(verb, &error, scope),
            None => lock_report(verb, &error),
        },
        HeldLockError::Oplog(error) => oplog_report(verb, &error),
        HeldLockError::Work(report) => report,
    })
}
