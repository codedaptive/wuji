use wuji_api::OplogStore;

use super::try_lock::try_lock;
use wuji_types::{lock_name_is_queued, LockName};
use super::{AcquiredLock, LockError, LockRecord};

pub fn acquire_lock_in(
    store: OplogStore<'_>,
    name: &LockName,
    me: &LockRecord,
) -> Result<AcquiredLock, LockError> {
    if lock_name_is_queued(name) {
        return super::acquire_waiting(store, name, me, std::time::Duration::ZERO, |_| {});
    }
    try_lock(store, name, me)
}
