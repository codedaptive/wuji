use std::path::Path;
use std::time::Instant;
use crate::{
    old_folder_left, oplog_path, Files, KillPidProbe, LockFolder, LogFile, SystemClock, SystemEntropy, SystemProcess,
};

impl Files {
    pub fn at(common: &Path) -> Self {
        Self {
            log: LogFile(oplog_path(common)),
            locks: LockFolder(common.join("wuji").join("locks")),
            pids: KillPidProbe,
            process: SystemProcess,
            clock: SystemClock(Instant::now()),
            entropy: SystemEntropy,
            old_folder: old_folder_left(common),
        }
    }
}
