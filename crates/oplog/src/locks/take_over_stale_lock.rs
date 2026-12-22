use std::ffi::OsString;
use wuji_api::{LockFiles, OplogStore};
use super::file_name::file_name;
use std::path::{Path, PathBuf};

use super::read_lock_file::read_lock_file;
use super::takeover_guard_path;
use super::write_new_lock_file::write_new_lock_file;
use super::{decide_lock_staleness, AcquiredLock, LockError, LockRecord, LockStaleness};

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
    let mut reap = OsString::from(guard_path.as_os_str());
    reap.push(format!(".reap-{}-{}", holder.pid, holder.since));
    let reap = PathBuf::from(reap);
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

struct TakeoverGuard<'a>(&'a dyn LockFiles, &'a str);

impl Drop for TakeoverGuard<'_> {
    fn drop(&mut self) {
        let _ = self.0.remove(self.1);
    }
}

fn replace_stale_lock(files: &dyn LockFiles, path: &Path, stale: &LockRecord, me: &LockRecord) -> Result<Option<AcquiredLock>, LockError> {
    match read_lock_file(files, path)? {
        None => return Ok(None),
        Some(current) if current != *stale => return Err(held(path, current)),
        Some(_) => {}
    }
    files.remove(file_name(path)?)?;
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
