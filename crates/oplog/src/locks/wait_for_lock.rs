use std::time::Duration;

use wuji_types::{lock_name_is_queued, LockName, LockError, LockRecord};
use super::{decide_lock_wait, AcquiredLock, LockWait};

const POLL: Duration = Duration::from_millis(20);

pub(super) fn wait_for_lock(
    name: &LockName,
    wait: Duration,
    notify: impl FnOnce(&LockRecord),
    mut take: impl FnMut() -> Result<AcquiredLock, LockError>,
    elapsed: impl Fn() -> Duration,
    mut sleep: impl FnMut(Duration),
) -> Result<AcquiredLock, LockError> {
    let mut notify = Some(notify);
    let mut removed = Vec::new();
    loop {
        let error = match take() {
            Ok(mut lock) => {
                removed.append(&mut lock.removed_guards);
                lock.removed_guards = removed;
                return Ok(lock);
            }
            Err(e) => e,
        };
        removed.extend(error.removed_guards().iter().cloned());
        let spent = elapsed();
        if decide_lock_wait(name, &error, spent, wait) == LockWait::Refuse {
            return Err(error.with_removed_guards(removed));
        }
        if let LockError::Held { holder, .. } | LockError::TakeoverInProgress { holder, .. } = &error {
            if let Some(notify) = notify.take() {
                notify(holder);
            }
        }
        if lock_name_is_queued(name) {
            sleep(POLL.min(wait.saturating_sub(elapsed())));
            if elapsed() >= wait {
                return Err(error.with_removed_guards(removed));
            }
        } else {
            sleep(POLL);
        }
    }
}
