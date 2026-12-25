use crate::LogMemory;
use std::time::Duration;
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{HeldLockError, LockError, LockName, LockRecord};

pub(crate) fn lock_notifying<G: ?Sized + GitRefs + GitHistory, T, E>(
    log: &LogMemory<'_, G>, name: &LockName, key: &str, wait: Duration,
    notify: impl FnOnce(&LockRecord), work: impl FnOnce() -> Result<T, E>,
) -> Result<T, HeldLockError<E>> {
    let path = wuji_types::lock_file_name(name).map_err(HeldLockError::Lock)?;
    let mut state = log.lock();
    if let Some((_, holder)) = state.locks.iter().find(|(held, _)| held == name) {
        let holder = holder.clone();
        drop(state);
        if wuji_types::lock_wait_bound(name, wait).is_some_and(|bound| bound > Duration::ZERO) {
            notify(&holder);
        }
        return Err(HeldLockError::Lock(LockError::Held {
            path: path.into(), holder, removed_guards: vec![],
        }));
    }
    let holder = LockRecord {
        pid: 1, host: state.host.clone(), key: key.into(), since: state.seconds, start: None,
    };
    state.locks.push((name.clone(), holder));
    drop(state);
    let result = work().map_err(HeldLockError::Work);
    let mut state = log.lock();
    let fault = state.release_faults.iter().position(|(held, _)| held == name)
        .map(|index| state.release_faults.remove(index).1);
    if matches!(fault, None | Some(LockError::NotOurs { holder: None, .. })) {
        state.locks.retain(|(held, _)| held != name);
    }
    drop(state);
    let released = fault.map_or(Ok(()), |error| Err(HeldLockError::Lock(error)));
    let value = result?;
    released.map(|()| value)
}
