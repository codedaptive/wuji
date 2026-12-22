use std::time::Duration;

use oplog::PidProbe;

pub(crate) struct FolderLocks<'a> {
    pub pids: &'a dyn PidProbe,
    pub folders_wait: Duration,
}
