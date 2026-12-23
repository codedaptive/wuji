use std::time::Duration;

use wuji_types::LockName;
use super::{LockError, LockWait};

const OPLOG_WAIT_BOUND: Duration = Duration::from_secs(10);

pub(crate) fn decide_lock_wait(
    name: &LockName,
    error: &LockError,
    waited: Duration,
    wait: Duration,
) -> LockWait {
    let bound = match name {
        LockName::Oplog => OPLOG_WAIT_BOUND,
        n if super::lock_name_is_queued(n) => wait,
        _ => return LockWait::Refuse,
    };
    match error {
        LockError::Held { .. } | LockError::TakeoverInProgress { .. } | LockError::Contended { .. }
            if waited < bound =>
        {
            LockWait::Retry
        }
        _ => LockWait::Refuse,
    }
}
