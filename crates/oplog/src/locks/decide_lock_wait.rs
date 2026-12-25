use std::time::Duration;

use wuji_types::{LockName, LockError};
use super::LockWait;

pub(crate) fn decide_lock_wait(
    name: &LockName,
    error: &LockError,
    waited: Duration,
    wait: Duration,
) -> LockWait {
    let Some(bound) = wuji_types::lock_wait_bound(name, wait) else {
        return LockWait::Refuse;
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
