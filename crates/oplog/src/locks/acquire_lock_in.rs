use wuji_api::OplogStore;

use super::try_lock::try_lock;
use super::{AcquiredLock, LockError, LockName, LockRecord};

pub fn acquire_lock_in(
    store: OplogStore<'_>,
    name: &LockName,
    me: &LockRecord,
) -> Result<AcquiredLock, LockError> {
    if name.is_queued() {
        return super::acquire_waiting(store, name, me, std::time::Duration::ZERO, |_| {});
    }
    try_lock(store, name, me)
}
