use std::time::Duration;

use wuji_api::LogOps;
use wuji_types::{HeldLockError, LockName, LockRecord, OpRecord};

use super::{lock_report, locked_act_waiting, oplog_report};
use crate::report::Report;

#[allow(clippy::too_many_arguments)]
pub fn locked_pair_act<L: LogOps, T>(
    log: &L,
    first: &LockName,
    second: &LockName,
    key: &str,
    wait: Duration,
    notice: &dyn Fn(&LockName, &LockRecord),
    verb: &str,
    act: impl FnOnce() -> Result<T, Report>,
) -> (Result<T, Report>, Vec<OpRecord>) {
    let mut recovered = Vec::new();
    let answer = log
        .with_lock(first, key, || {
            let (answer, records) = locked_act_waiting(log, second, key, wait, notice, verb, None, act);
            recovered = records;
            answer
        })
        .map_err(|error| match error {
            HeldLockError::Lock(error) => lock_report(verb, &error),
            HeldLockError::Oplog(error) => oplog_report(verb, &error),
            HeldLockError::Work(report) => report,
        });
    (answer, recovered)
}
