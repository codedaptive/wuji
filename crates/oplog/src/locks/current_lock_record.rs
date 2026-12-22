use super::{host_name, LockError, LockRecord, PidProbe, PidState};
use crate::store::unix_now;

pub(crate) fn current_lock_record(key: &str, pids: &dyn PidProbe) -> Result<LockRecord, LockError> {
    let pid = std::process::id();
    let start = match pids.pid_state(pid) {
        PidState::Alive(start) => start,
        _ => None,
    };
    Ok(LockRecord { pid, host: host_name()?, key: key.to_string(), since: unix_now(), start })
}
