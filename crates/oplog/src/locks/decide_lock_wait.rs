use std::time::Duration;

use super::{LockError, LockName, LockWait};

const OPLOG_WAIT_BOUND: Duration = Duration::from_secs(10);

pub(crate) fn decide_lock_wait(
    name: &LockName,
    error: &LockError,
    waited: Duration,
    folders_wait: Duration,
) -> LockWait {
    let bound = match name {
        LockName::Oplog => OPLOG_WAIT_BOUND,
        LockName::Folders | LockName::Folder(_) => folders_wait,
        LockName::Join(_) | LockName::Land | LockName::Rename => return LockWait::Refuse,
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
