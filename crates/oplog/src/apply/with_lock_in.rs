use wuji_api::OplogStore;

use super::folders_wait_default::FOLDERS_WAIT_DEFAULT;
use super::join_wait_default::JOIN_WAIT_DEFAULT;
use super::{with_lock_waiting_in, HeldLockError};
use crate::locks::LockName;

pub fn with_lock_in<T, E, G: ?Sized>(
    git: &G,
    store: OplogStore<'_>,
    name: &LockName,
    key: &str,
    work: impl FnOnce() -> Result<T, E>,
) -> Result<T, HeldLockError<E>> {
    let wait = if matches!(name, LockName::Join(_)) { JOIN_WAIT_DEFAULT } else { FOLDERS_WAIT_DEFAULT };
    with_lock_waiting_in(git, store, name, key, wait, work)
}
