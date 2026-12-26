use std::time::Duration;

use wuji_api::LogOps;
use wuji_types::{HeldLockError, LockName, LockRecord, OpRecord};

use super::{busy_lock_report, lock_report, locked_act_waiting, oplog_report, waiting};
use crate::report::Report;

#[allow(clippy::too_many_arguments)]
pub fn locked_two_act_waiting<L: LogOps, T>(
    log: &L,
    names: (&LockName, Option<&LockName>),
    key: &str,
    wait: Duration,
    notice: &dyn Fn(&LockName, &LockRecord),
    verb: &str,
    scope: Option<&str>,
    act: impl FnOnce() -> Result<T, Report>,
) -> (Result<T, Report>, Vec<OpRecord>) {
    let (first, second) = names;
    let Some(second) = second.filter(|second| *second != first) else {
        return locked_act_waiting(log, first, key, wait, notice, verb, scope, act);
    };
    let (outer, inner) = in_key_order(first, second);
    let mut recovered = Vec::new();
    let answer = log
        .with_lock_notifying(outer, key, wait, waiting(outer, notice), || {
            let (answer, records) = locked_act_waiting(log, inner, key, wait, notice, verb, scope, act);
            recovered = records;
            answer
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

fn in_key_order<'a>(first: &'a LockName, second: &'a LockName) -> (&'a LockName, &'a LockName) {
    match (first, second) {
        (LockName::Join(a) | LockName::Folder(a), LockName::Join(b) | LockName::Folder(b)) if b < a => (second, first),
        _ => (first, second),
    }
}
