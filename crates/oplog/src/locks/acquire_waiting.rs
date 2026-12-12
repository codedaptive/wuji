//! One queue entry across all attempts. Never retain a ticket while running the caller's work.

use std::path::Path;
use std::time::{Duration, Instant};

use super::acquire_lock::try_lock;
use super::ticket::Ticket;
use super::{decide_lock_wait, AcquiredLock, LockError, LockName, LockRecord, LockWait, PidProbe};

const POLL: Duration = Duration::from_millis(20);

pub(crate) fn acquire_waiting(
    common: &Path,
    name: &LockName,
    me: &LockRecord,
    probe: &dyn PidProbe,
    wait: Duration,
    notify: impl FnOnce(&LockRecord),
) -> Result<AcquiredLock, LockError> {
    let start = Instant::now();
    let ticket = matches!(name, LockName::Join(_) | LockName::Folders)
        .then(|| Ticket::enter(common, name, me))
        .transpose()?;
    wait_for_lock(
        name,
        wait,
        notify,
        || {
            if let Some(ticket) = &ticket {
                ticket.check(&me.host, probe)?;
            }
            try_lock(common, name, me, probe)
        },
        || start.elapsed(),
        std::thread::sleep,
    )
}

/// Always try once, including at zero, so stale holders are reclaimed immediately. A late
/// wakeup must not start another take. Guard removals belong to the entire acquisition.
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
        if matches!(name, LockName::Join(_) | LockName::Folders) {
            sleep(POLL.min(wait.saturating_sub(elapsed())));
            if elapsed() >= wait {
                return Err(error.with_removed_guards(removed));
            }
        } else {
            sleep(POLL);
        }
    }
}
