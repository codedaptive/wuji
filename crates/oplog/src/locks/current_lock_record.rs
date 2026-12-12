//! The single record used for this writer's lock and its guards.
//! No unit test for the OS reads. tests/oplog/zombie_holder.rs checks the published record.

use super::{host_name, LockError, LockRecord};
use crate::store::unix_now;

pub(crate) fn current_lock_record(key: &str) -> Result<LockRecord, LockError> {
    let pid = std::process::id();
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    let start = match super::process_info::process_info(pid) {
        Some(super::PidState::Alive(start)) => start,
        _ => None,
    };
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    let start = None;
    Ok(LockRecord { pid, host: host_name()?, key: key.to_string(), since: unix_now(), start })
}
