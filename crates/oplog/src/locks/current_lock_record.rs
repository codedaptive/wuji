use wuji_types::{LockError, LockRecord, PidState};
use crate::store::unix_seconds;
use wuji_api::OplogStore;

pub(crate) fn current_lock_record(store: OplogStore<'_>, key: &str) -> Result<LockRecord, LockError> {
    let pid = store.process.pid();
    let start = match store.pids.pid_state(pid) {
        PidState::Alive(start) => start,
        _ => None,
    };
    Ok(LockRecord { pid, host: store.process.host_name()?, key: key.to_string(), since: unix_seconds(store), start })
}
