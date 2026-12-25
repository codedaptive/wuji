use std::time::Duration;

use wuji_api::LogOps;
use wuji_types::{HeldLockError, LockError, LockName, LockRecord, OpRecord};

use super::{lock_report, oplog_report, waiting};
use crate::report::Report;

pub fn locked_zone<L: LogOps>(
    log: &L,
    zone: &str,
    key: &str,
    wait: Duration,
    notice: &dyn Fn(&LockName, &LockRecord),
    act: impl FnOnce() -> Result<(), Report>,
) -> (Result<Option<LockRecord>, Report>, Vec<OpRecord>) {
    const VERB: &str = "after-publish";
    let name = LockName::Join(zone.to_owned());
    let mut recovered = Vec::new();
    let result = log.with_lock_notifying(&name, key, wait, waiting(&name, notice), || {
        match log.recover() {
            Ok(records) => recovered = records,
            Err(stop) => {
                recovered = stop.closed;
                return Err(oplog_report(VERB, &stop.error));
            }
        }
        act()
    });
    let answer = match result {
        Ok(()) => Ok(None),
        Err(HeldLockError::Lock(LockError::Held { holder, .. } | LockError::TakeoverInProgress { holder, .. })) => {
            Ok(Some(holder))
        }
        Err(HeldLockError::Lock(error)) => Err(lock_report(VERB, &error)),
        Err(HeldLockError::Oplog(error)) => Err(oplog_report(VERB, &error)),
        Err(HeldLockError::Work(report)) => Err(report),
    };
    (answer, recovered)
}
