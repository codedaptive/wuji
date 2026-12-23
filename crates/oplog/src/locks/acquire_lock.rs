use std::path::Path;

use wuji_api::OplogStore;
use wuji_types::LockName;
use super::{AcquiredLock, LockError, LockRecord, PidProbe};

pub fn acquire_lock(
    common: &Path,
    name: &LockName,
    me: &LockRecord,
    probe: &dyn PidProbe,
) -> Result<AcquiredLock, LockError> {
    super::acquire_lock_in(OplogStore { pids: probe, ..oplog_files::Files::at(common).store() }, name, me)
}
