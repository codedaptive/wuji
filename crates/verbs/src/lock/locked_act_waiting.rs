use std::time::Duration;

use wuji_api::LogOps;
use wuji_types::{HeldLockError, LockName, LockRecord, OpRecord};

use super::{busy_lock_report, lock_report, oplog_report, waiting};
use crate::report::Report;

#[allow(clippy::too_many_arguments)]
pub fn locked_act_waiting<L: LogOps, T>(
    log: &L,
    name: &LockName,
    key: &str,
    wait: Duration,
    notice: &dyn Fn(&LockName, &LockRecord),
    verb: &str,
    scope: Option<&str>,
    act: impl FnOnce() -> Result<T, Report>,
) -> (Result<T, Report>, Vec<OpRecord>) {
    let mut recovered = Vec::new();
    let answer = log
        .with_lock_notifying(name, key, wait, waiting(name, notice), || {
            match log.recover() {
                Ok(records) => recovered = records,
                Err(stop) => {
                    recovered = stop.closed;
                    return Err(oplog_report(verb, &stop.error));
                }
            }
            act()
        })
        .map_err(|error| match error {
            HeldLockError::Lock(error) => match scope {
                Some(scope) => busy_lock_report(verb, &error, scope),
                None => lock_report(verb, &error),
            },
            HeldLockError::Oplog(error) => oplog_report(verb, &error),
            HeldLockError::Work(report) => report,
        });
    (answer, recovered)
}
