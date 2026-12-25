use crate::{Clock, Entropy, LockFiles, OpLogFile, PidProbe, ThisProcess};
use std::path::Path;

#[derive(Clone, Copy)]
pub struct OplogStore<'a> {
    pub log: &'a dyn OpLogFile,
    pub locks: &'a dyn LockFiles,
    pub pids: &'a dyn PidProbe,
    pub process: &'a dyn ThisProcess,
    pub clock: &'a dyn Clock,
    pub entropy: &'a dyn Entropy,
    pub old_folder_left: Option<&'a Path>,
}
