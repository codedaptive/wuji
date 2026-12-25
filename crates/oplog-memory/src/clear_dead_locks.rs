use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{lock_file_name, LockError, LockName};

pub(crate) fn clear_dead_locks<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>, held: &[LockName],
) -> Result<Vec<String>, LockError> {
    let held = held.iter().map(lock_file_name).collect::<Result<Vec<_>, _>>()?;
    let mut live = Vec::new();
    for (name, holder) in &log.lock().locks {
        let file = lock_file_name(name)?;
        if !held.contains(&file) {
            live.push((file, holder.clone()));
        }
    }
    match live.into_iter().min_by(|a, b| a.0.cmp(&b.0)) {
        Some((file, holder)) => {
            Err(LockError::Held { path: file.into(), holder, removed_guards: vec![] })
        }
        None => Ok(vec![]),
    }
}
