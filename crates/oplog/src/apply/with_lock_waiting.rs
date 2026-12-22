use std::path::Path;
use std::time::Duration;

use gitio::Git;

use super::{with_lock_notifying, HeldLockError, LockRequest};
use crate::locks::{LockName, PidProbe};

pub fn with_lock_waiting<T, E>(
    git: &Git,
    common: &Path,
    name: &LockName,
    key: &str,
    wait: Duration,
    pids: &dyn PidProbe,
    work: impl FnOnce() -> Result<T, E>,
) -> Result<T, HeldLockError<E>> {
    with_lock_notifying(LockRequest { git, common, name, key, wait, pids }, |_| {}, work)
}
