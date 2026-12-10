//! Runs one step of making or widening a folder while holding the folders lock, waiting a bounded time for a held one.
//! No unit test: it takes and releases a real lock file, sleeps between takes, writes and reads its host and pid
//! record, and appends to the op log. The integration group is to cover, in a throwaway repository: work runs with
//! `wuji/locks/folders.lock` present and the file is gone after; a stale lock left by a dead pid is taken over at once
//! and a lock-takeover op is logged before work runs; a dead same-host takeover guard removed during the acquire is
//! logged as one takeover-guard-removal op, both when the acquire wins the lock and when it refuses; a work error is
//! returned and the lock is still released. tests/folders/folders_wait.rs covers the bound: a holder released inside it
//! is waited out and the make succeeds; one kept past it is refused as FolderError::Lock.

use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::{with_lock_waiting, HeldLockError, LockName, PidProbe};

use super::FolderError;

/// Takes oplog's folders lock (LockName::Folders) under `common` for holder key `key` and runs `work` through
/// oplog::with_lock_waiting, which logs the takeover-guard-removal ops and the lock-takeover op in the order its
/// doc gives, runs work under the lock and releases the lock whatever work returned. A lock held by a live pid is
/// waited for up to `folders_wait`, then refused as FolderError::Lock; a dead holder is taken over without waiting;
/// a zero `folders_wait` refuses a held lock at once. HeldLockError::Lock becomes FolderError::Lock,
/// HeldLockError::Oplog becomes FolderError::Oplog, and work's own FolderError is returned untouched.
pub(crate) fn with_folders_lock<T>(
    git: &Git,
    common: &Path,
    key: &str,
    folders_wait: Duration,
    pids: &dyn PidProbe,
    work: impl FnOnce() -> Result<T, FolderError>,
) -> Result<T, FolderError> {
    with_lock_waiting(git, common, &LockName::Folders, key, folders_wait, pids, work).map_err(|e| match e {
        HeldLockError::Lock(e) => FolderError::Lock(e),
        HeldLockError::Oplog(e) => FolderError::Oplog(e),
        HeldLockError::Work(e) => e,
    })
}
