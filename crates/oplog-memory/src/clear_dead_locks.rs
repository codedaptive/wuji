use crate::clear_dead_locks_retake::clear_dead_locks_retake;
use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs, PidProbe};
use wuji_types::{decide_lock_staleness, lock_file_name, LockError, LockName, LockStaleness};

pub(crate) fn clear_dead_locks<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>, held: &[LockName],
) -> Result<Vec<String>, LockError> {
    let held = held.iter().map(lock_file_name).collect::<Result<Vec<_>, _>>()?;
    let (mut unheld, host) = {
        let state = log.lock();
        let mut unheld = Vec::new();
        for (name, holder) in &state.locks {
            let file = lock_file_name(name)?;
            if !held.contains(&file) {
                unheld.push((file, name.clone(), holder.clone()));
            }
        }
        (unheld, state.host.clone())
    };
    unheld.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    for (file, _, holder) in &unheld {
        if decide_lock_staleness(holder, &host, log.pid_state(holder.pid)) != LockStaleness::Stale {
            return Err(LockError::Held {
                path: file.into(), holder: holder.clone(), removed_guards: vec![],
            });
        }
    }
    let mut state = log.lock();
    let (files, left) =
        clear_dead_locks_retake(unheld, &state.locks, &state.host, |pid| state.pid_state(pid))?;
    state.locks = left;
    Ok(files)
}
