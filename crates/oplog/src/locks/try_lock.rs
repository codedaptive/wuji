use std::path::Path;

use super::read_lock_file::read_lock_file;
use super::take_over_stale_lock::take_over_stale_lock;
use super::write_new_lock_file::write_new_lock_file;
use super::{
    decide_lock_staleness, lock_path, AcquiredLock, LockError, LockName, LockRecord, LockStaleness,
    PidProbe,
};

const ATTEMPTS: usize = 3;

pub(super) fn try_lock(
    common: &Path,
    name: &LockName,
    me: &LockRecord,
    probe: &dyn PidProbe,
) -> Result<AcquiredLock, LockError> {
    let mut removed = Vec::new();
    match acquire_recording_removals(common, name, me, probe, &mut removed) {
        Ok(mut lock) => {
            lock.removed_guards = removed;
            Ok(lock)
        }
        Err(e) => Err(e.with_removed_guards(removed)),
    }
}

fn acquire_recording_removals(
    common: &Path,
    name: &LockName,
    me: &LockRecord,
    probe: &dyn PidProbe,
    removed_guards: &mut Vec<LockRecord>,
) -> Result<AcquiredLock, LockError> {
    let path = lock_path(common, name)?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|source| LockError::Io {
            path: dir.to_path_buf(),
            source,
            removed_guards: Vec::new(),
        })?;
    }
    for _ in 0..ATTEMPTS {
        if write_new_lock_file(&path, me)? {
            return Ok(AcquiredLock {
                path,
                record: me.clone(),
                took_over: None,
                removed_guards: Vec::new(),
            });
        }
        let Some(holder) = read_lock_file(&path)? else {
            continue;
        };
        match decide_lock_staleness(&holder, &me.host, probe.pid_state(holder.pid)) {
            LockStaleness::Held => {
                return Err(LockError::Held {
                    path,
                    holder,
                    removed_guards: Vec::new(),
                })
            }
            LockStaleness::Stale => {
                if let Some(lock) = take_over_stale_lock(&path, &holder, me, probe, removed_guards)? {
                    return Ok(lock);
                }
            }
        }
    }
    Err(LockError::Contended {
        path,
        removed_guards: Vec::new(),
    })
}
