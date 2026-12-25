use wuji_types::LockRecord;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct JudgedLock {
    pub(super) path: PathBuf,
    pub(super) guard: Option<LockRecord>,
    pub(super) dead: Vec<(String, LockRecord)>,
}
