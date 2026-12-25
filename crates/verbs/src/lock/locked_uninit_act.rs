use std::time::Duration;

use wuji_api::LogOps;
use wuji_types::{HeldLockError, LockName, LockRecord, OpRecord};

use super::{lock_report, locked_act_waiting, oplog_report, waiting};
use crate::report::Report;

#[allow(clippy::too_many_arguments)]
pub fn locked_uninit_act<L: LogOps, T>(
    log: &L,
    zones: &[String],
    key: &str,
    folders_wait: Duration,
    join_wait: Duration,
    notice: &dyn Fn(&LockName, &LockRecord),
    verb: &str,
    act: impl FnOnce() -> Result<T, Report>,
) -> (Result<T, Report>, Vec<OpRecord>) {
    let mut sorted = zones.to_vec();
    sorted.sort();
    sorted.dedup();
    let mut names = std::iter::once(LockName::Land).chain(sorted.into_iter().map(LockName::Join));
    let mut recovered = Vec::new();
    let answer = hold(log, &mut names, key, join_wait, notice, verb, || {
        let (answer, records) =
            locked_act_waiting(log, &LockName::Folders, key, folders_wait, notice, verb, None, act);
        recovered = records;
        answer
    });
    (answer, recovered)
}

fn hold<L: LogOps, T>(
    log: &L,
    names: &mut impl Iterator<Item = LockName>,
    key: &str,
    join_wait: Duration,
    notice: &dyn Fn(&LockName, &LockRecord),
    verb: &str,
    act: impl FnOnce() -> Result<T, Report>,
) -> Result<T, Report> {
    let Some(name) = names.next() else { return act() };
    log.with_lock_notifying(&name, key, join_wait, waiting(&name, notice), || {
        hold(log, names, key, join_wait, notice, verb, act)
    })
    .map_err(|error| match error {
        HeldLockError::Lock(error) => lock_report(verb, &error),
        HeldLockError::Oplog(error) => oplog_report(verb, &error),
        HeldLockError::Work(report) => report,
    })
}
