//! Runs one piece of work while holding a named lock, as with_lock_waiting does with the default join and folders bounds.
//! with_lock_tests checks the default bound is 120 s. The call itself has no unit test: it is with_lock_waiting
//! with a fixed bound, which takes real lock files. Covered by the crate's
//! integration tests (tests/oplog/with_lock.rs), in a throwaway repository: a held `folders` is waited for and won
//! through with_lock too; with_lock_waiting's header names the rest.

use std::path::Path;
use std::time::Duration;

use gitio::Git;

use super::{with_lock_waiting, HeldLockError};
use crate::locks::{LockName, PidProbe};

/// The default bound a held `folders` is waited for, SPEC-oplog WO-oplog-3 (Names); callers that need their own
/// bound use with_lock_waiting.
pub(super) const FOLDERS_WAIT_DEFAULT: Duration = Duration::from_secs(120);

/// Default wait for each zone's join lock.
pub const JOIN_WAIT_DEFAULT: Duration = Duration::from_secs(600);

/// As with_lock_waiting, with the default bound for this lock.
pub fn with_lock<T, E>(
    git: &Git,
    common: &Path,
    name: &LockName,
    key: &str,
    pids: &dyn PidProbe,
    work: impl FnOnce() -> Result<T, E>,
) -> Result<T, HeldLockError<E>> {
    let wait = if matches!(name, LockName::Join(_)) { JOIN_WAIT_DEFAULT } else { FOLDERS_WAIT_DEFAULT };
    with_lock_waiting(git, common, name, key, wait, pids, work)
}
