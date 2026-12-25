use wuji_types::{decide_lock_staleness, LockError, LockName, LockRecord, LockStaleness, PidState};

pub(crate) fn clear_dead_locks_retake(
    mut unheld: Vec<(String, LockName, LockRecord)>,
    locks: &[(LockName, LockRecord)],
    host: &str,
    pid_state: impl Fn(u32) -> PidState,
) -> Result<(Vec<String>, Vec<(LockName, LockRecord)>), LockError> {
    unheld.retain(|(_, dn, dh)| locks.iter().any(|(n, h)| dn == n && dh == h));
    for (file, _, holder) in &unheld {
        if decide_lock_staleness(holder, host, pid_state(holder.pid)) != LockStaleness::Stale {
            return Err(LockError::Held {
                path: file.into(), holder: holder.clone(), removed_guards: vec![],
            });
        }
    }
    let left = locks
        .iter()
        .filter(|(n, h)| !unheld.iter().any(|(_, dn, dh)| dn == n && dh == h))
        .cloned()
        .collect();
    Ok((unheld.into_iter().map(|(file, _, _)| file).collect(), left))
}
