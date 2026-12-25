use std::time::Duration;

use wuji_api::LogOps;
use wuji_types::{LockName, LockRecord, OpRecord};

use super::locked_act_waiting;
use crate::report::Report;

pub fn locked_act<L: LogOps, T>(
    log: &L,
    name: &LockName,
    key: &str,
    wait: Duration,
    notice: &dyn Fn(&LockName, &LockRecord),
    verb: &str,
    act: impl FnOnce() -> Result<T, Report>,
) -> (Result<T, Report>, Vec<OpRecord>) {
    locked_act_waiting(log, name, key, wait, notice, verb, None, act)
}
