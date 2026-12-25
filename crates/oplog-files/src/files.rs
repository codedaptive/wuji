use std::path::PathBuf;
use crate::{KillPidProbe, LockFolder, LogFile, SystemClock, SystemEntropy, SystemProcess};

pub struct Files {
    pub(crate) log: LogFile,
    pub(crate) locks: LockFolder,
    pub(crate) pids: KillPidProbe,
    pub(crate) process: SystemProcess,
    pub(crate) clock: SystemClock,
    pub(crate) entropy: SystemEntropy,
    pub(crate) old_folder: Option<PathBuf>,
}
