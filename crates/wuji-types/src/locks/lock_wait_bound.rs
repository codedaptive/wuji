use std::time::Duration;

use super::{lock_name_is_queued, LockName};

const OPLOG_WAIT_BOUND: Duration = Duration::from_secs(10);

pub fn lock_wait_bound(name: &LockName, wait: Duration) -> Option<Duration> {
    match name {
        LockName::Oplog => Some(OPLOG_WAIT_BOUND),
        _ if lock_name_is_queued(name) => Some(wait),
        _ => None,
    }
}
