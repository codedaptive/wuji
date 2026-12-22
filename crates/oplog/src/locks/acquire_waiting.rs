use std::path::Path;
use std::time::{Duration, Instant};

use super::ticket::Ticket;
use super::try_lock::try_lock;
use super::wait_for_lock::wait_for_lock;
use super::{AcquiredLock, LockError, LockName, LockRecord, PidProbe};

pub(crate) fn acquire_waiting(
    common: &Path,
    name: &LockName,
    me: &LockRecord,
    probe: &dyn PidProbe,
    wait: Duration,
    notify: impl FnOnce(&LockRecord),
) -> Result<AcquiredLock, LockError> {
    let start = Instant::now();
    let ticket = name
        .is_queued()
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
