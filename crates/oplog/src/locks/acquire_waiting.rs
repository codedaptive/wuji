use wuji_api::OplogStore;
use std::time::Duration;

use super::ticket::Ticket;
use super::try_lock::try_lock;
use super::wait_for_lock::wait_for_lock;
use wuji_types::{lock_name_is_queued, LockName};
use super::{AcquiredLock, LockError, LockRecord};

pub(crate) fn acquire_waiting(
    store: OplogStore<'_>,
    name: &LockName,
    me: &LockRecord,
    wait: Duration,
    notify: impl FnOnce(&LockRecord),
) -> Result<AcquiredLock, LockError> {
    let start = store.clock.monotonic();
    let ticket = lock_name_is_queued(name)
        .then(|| Ticket::enter(store, name, me))
        .transpose()?;
    wait_for_lock(
        name,
        wait,
        notify,
        || {
            if let Some(ticket) = &ticket {
                ticket.check(&me.host, store.pids)?;
            }
            try_lock(store, name, me)
        },
        || store.clock.monotonic().saturating_sub(start),
        |duration| store.clock.sleep(duration),
    )
}
