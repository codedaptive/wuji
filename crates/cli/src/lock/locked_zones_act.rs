//! After-publish holds land throughout, but never holds one zone hostage while it waits for another.

use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::{recover, with_lock_notifying, HeldLockError, KillPidProbe, LockError, LockName, LockRecord};

use super::{lock_report, oplog_report, waiting};
use crate::moot::note_recovered;
use crate::report::Report;

/// Only an acquisition timeout skips this zone. A recovery, work or release error stops the run.
pub(crate) fn locked_zone(
    git: &Git,
    common: &Path,
    zone: &str,
    key: &str,
    wait: Duration,
    act: impl FnOnce() -> Result<(), Report>,
) -> Result<Option<LockRecord>, Report> {
    const VERB: &str = "after-publish";
    let name = LockName::Join(zone.to_owned());
    let result = with_lock_notifying(git, common, &name, key, wait, &KillPidProbe, waiting(&name), || {
        note_recovered(&recover(git, common).map_err(|error| oplog_report(VERB, &error))?);
        act()
    });
    match result {
        Ok(()) => Ok(None),
        Err(HeldLockError::Lock(LockError::Held { holder, .. } | LockError::TakeoverInProgress { holder, .. })) => {
            Ok(Some(holder))
        }
        Err(HeldLockError::Lock(error)) => Err(lock_report(VERB, &error)),
        Err(HeldLockError::Oplog(error)) => Err(oplog_report(VERB, &error)),
        Err(HeldLockError::Work(report)) => Err(report),
    }
}
