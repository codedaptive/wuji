use super::{clear_dead_locks_in, PidProbe};
use std::path::Path;
use wuji_types::{LockName, LockError};

pub fn clear_dead_locks(common: &Path, held: &[LockName], pids: &dyn PidProbe) -> Result<Vec<String>, LockError> {
    clear_dead_locks_in(wuji_api::OplogStore { pids, ..oplog_files::Files::at(common).store() }, held)
}
