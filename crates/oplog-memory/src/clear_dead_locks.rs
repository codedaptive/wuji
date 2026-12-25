use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{lock_file_name, LockError, LockName, LockRecord, PidState};

pub(crate) fn clear_dead_locks<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>, held: &[LockName],
) -> Result<Vec<String>, LockError> {
    let held = held.iter().map(lock_file_name).collect::<Result<Vec<_>, _>>()?;
    let mut state = log.lock();
    let mut unheld = Vec::new();
    for (name, holder) in &state.locks {
        let file = lock_file_name(name)?;
        if !held.contains(&file) {
            unheld.push((file, name.clone(), holder.clone()));
        }
    }
    unheld.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    for (file, _, holder) in &unheld {
        let pid = state.pids.get(&holder.pid).copied().unwrap_or(PidState::Alive(None));
        if !is_dead(holder, &state.host, pid) {
            return Err(LockError::Held {
                path: file.into(), holder: holder.clone(), removed_guards: vec![],
            });
        }
    }
    state.locks.retain(|(name, _)| !unheld.iter().any(|(_, dead, _)| dead == name));
    Ok(unheld.into_iter().map(|(file, _, _)| file).collect())
}

fn is_dead(holder: &LockRecord, this_host: &str, state: PidState) -> bool {
    if !local_name(&holder.host).eq_ignore_ascii_case(local_name(this_host)) {
        return false;
    }
    match state {
        PidState::Dead | PidState::Zombie => true,
        PidState::Alive(Some(start)) => holder.start.is_some_and(|old| old != start),
        PidState::Alive(None) => false,
    }
}

fn local_name(host: &str) -> &str {
    let name = host.strip_suffix('.').unwrap_or(host);
    match name.split_once('.') {
        Some((label, suffix)) if !label.is_empty() && suffix.eq_ignore_ascii_case("local") => label,
        _ => name,
    }
}
