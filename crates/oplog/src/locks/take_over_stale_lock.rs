use std::path::Path;
use wuji_api::{LockFiles, OplogStore};

use super::file_name::file_name;
use super::read_lock_file::read_lock_file;
use super::reap_guard_path::reap_guard_path;
use super::remove_stale_lock::remove_stale_lock;
use super::takeover_guard::TakeoverGuard;
use super::takeover_guard_path;
use super::write_new_lock_file::write_new_lock_file;
use wuji_types::{LockError, LockRecord};
use super::{decide_lock_staleness, AcquiredLock, LockStaleness};

pub(crate) fn take_over_stale_lock(
    store: OplogStore<'_>,
    path: &Path,
    stale: &LockRecord,
    me: &LockRecord,

    removed_guards: &mut Vec<LockRecord>,
) -> Result<Option<AcquiredLock>, LockError> {
    let files = store.locks;
    let guard_path = takeover_guard_path(path);
    if !write_new_lock_file(files, &guard_path, me)? {
        let Some(holder) = read_lock_file(files, &guard_path)? else {
            return Ok(None);
        };
        if decide_lock_staleness(&holder, &me.host, store.pids.pid_state(holder.pid)) == LockStaleness::Held {
            return Err(LockError::TakeoverInProgress { path: guard_path, holder, removed_guards: Vec::new() });
        }
        if !remove_guard_if_held_by(files, &guard_path, &holder, me)? {
            return Ok(None);
        }
        removed_guards.push(holder);
        if !write_new_lock_file(files, &guard_path, me)? {
            return match read_lock_file(files, &guard_path)? {
                Some(holder) => {
                    Err(LockError::TakeoverInProgress { path: guard_path, holder, removed_guards: Vec::new() })
                }
                None => Ok(None),
            };
        }
    }
    let _guard = TakeoverGuard(files, file_name(&guard_path)?);
    replace_stale_lock(files, path, stale, me)
}

fn remove_guard_if_held_by(files: &dyn LockFiles, guard_path: &Path, holder: &LockRecord, me: &LockRecord) -> Result<bool, LockError> {
    let reap = reap_guard_path(guard_path, holder);
    if !write_new_lock_file(files, &reap, me)? {
        return match read_lock_file(files, &reap)? {
            Some(h) => Err(LockError::TakeoverInProgress { path: reap, holder: h, removed_guards: Vec::new() }),
            None => Ok(false),
        };
    }
    let _reap = TakeoverGuard(files, file_name(&reap)?);
    if read_lock_file(files, guard_path)?.as_ref() != Some(holder) {
        return Ok(false);
    }
    files.remove(file_name(guard_path)?)
}

fn replace_stale_lock(files: &dyn LockFiles, path: &Path, stale: &LockRecord, me: &LockRecord) -> Result<Option<AcquiredLock>, LockError> {
    if !remove_stale_lock(files, path, stale)? {
        return Ok(None);
    }
    if write_new_lock_file(files, path, me)? {
        return Ok(Some(AcquiredLock {
            path: path.to_path_buf(),
            record: me.clone(),
            took_over: Some(stale.clone()),
            removed_guards: Vec::new(),
        }));
    }
    match read_lock_file(files, path)? {
        Some(current) => Err(held(path, current)),
        None => Ok(None),
    }
}

fn held(path: &Path, holder: LockRecord) -> LockError {
    LockError::Held {
        path: path.to_path_buf(),
        holder,
        removed_guards: Vec::new(),
    }
}
