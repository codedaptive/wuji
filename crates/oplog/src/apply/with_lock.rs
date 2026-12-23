use std::path::Path;

use wuji_types::{HeldLockError, LockName};
use crate::PidProbe;

pub fn with_lock<T, E, G: ?Sized>(
    git: &G,
    common: &Path,
    name: &LockName,
    key: &str,
    pids: &dyn PidProbe,
    work: impl FnOnce() -> Result<T, E>,
) -> Result<T, HeldLockError<E>> {
    super::with_lock_in(git, wuji_api::OplogStore { pids, ..oplog_files::Files::at(common).store() }, name, key, work)
}
