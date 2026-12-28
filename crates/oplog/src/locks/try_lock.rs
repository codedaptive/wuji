use wuji_api::OplogStore;

use super::read_lock_file::read_lock_file;
use super::take_over_stale_lock::take_over_stale_lock;
use super::write_new_lock_file::write_new_lock_file;
use wuji_types::{decide_lock_staleness, LockError, LockName, LockRecord, LockStaleness};
use super::{lock_path_in, AcquiredLock};

const ATTEMPTS: usize = 3;

pub(super) fn try_lock(
    store: OplogStore<'_>,
    name: &LockName,
    me: &LockRecord,
) -> Result<AcquiredLock, LockError> {
    let mut removed = Vec::new();
    match acquire_recording_removals(store, name, me, &mut removed) {
        Ok(mut lock) => {
            lock.removed_guards = removed;
            Ok(lock)
        }
        Err(e) => Err(e.with_removed_guards(removed)),
    }
}

fn acquire_recording_removals(
    store: OplogStore<'_>,
    name: &LockName,
    me: &LockRecord,
    removed_guards: &mut Vec<LockRecord>,
) -> Result<AcquiredLock, LockError> {
    let path = lock_path_in(store, name)?;
    for _ in 0..ATTEMPTS {
        let mut holder = read_lock_file(store.locks, &path)?;
        if holder.is_none() {
            if write_new_lock_file(store.locks, &path, me)? {
                return Ok(AcquiredLock {
                    path,
                    record: me.clone(),
                    took_over: None,
                    removed_guards: Vec::new(),
                });
            }
            holder = read_lock_file(store.locks, &path)?;
        }
        let Some(holder) = holder else {
            continue;
        };
        match decide_lock_staleness(&holder, &me.host, store.pids.pid_state(holder.pid)) {
            LockStaleness::Held => {
                return Err(LockError::Held {
                    path,
                    holder,
                    removed_guards: Vec::new(),
                })
            }
            LockStaleness::Stale => {
                if let Some(lock) = take_over_stale_lock(store, &path, &holder, me, removed_guards)? {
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
