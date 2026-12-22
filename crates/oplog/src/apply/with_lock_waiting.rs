use std::path::Path;
use std::time::Duration;
use crate::{LockName, PidProbe, HeldLockError};

pub fn with_lock_waiting<T, E, G: ?Sized>(
    _git: &G,
    common: &Path,
    name: &LockName,
    key: &str,
    wait: Duration,
    pids: &dyn PidProbe,
    work: impl FnOnce() -> Result<T, E>,
) -> Result<T, HeldLockError<E>> {
    super::with_lock_waiting_in(_git, wuji_api::OplogStore { pids, ..oplog_files::Files::at(common).store() }, name, key, wait, work)
}
