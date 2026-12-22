use std::path::Path;

use super::try_lock::try_lock;
use super::{AcquiredLock, LockError, LockName, LockRecord, PidProbe};

pub fn acquire_lock(
    common: &Path,
    name: &LockName,
    me: &LockRecord,
    probe: &dyn PidProbe,
) -> Result<AcquiredLock, LockError> {
    if name.is_queued() {
        return super::acquire_waiting(common, name, me, probe, std::time::Duration::ZERO, |_| {});
    }
    try_lock(common, name, me, probe)
}
