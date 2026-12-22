use wuji_api::OplogStore;
use std::time::Duration;



use super::{with_lock_notifying_in, HeldLockError};
use crate::locks::{LockName};

pub fn with_lock_waiting_in<T, E, G: ?Sized>(
    _git: &G,
    store: OplogStore<'_>,
    name: &LockName,
    key: &str,
    wait: Duration,
    work: impl FnOnce() -> Result<T, E>,
) -> Result<T, HeldLockError<E>> {
    with_lock_notifying_in(store, name, key, wait, |_| {}, work)
}
