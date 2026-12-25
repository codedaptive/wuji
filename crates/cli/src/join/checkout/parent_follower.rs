use std::path::PathBuf;

use wuji_types::LockName;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ParentFollower {
    pub path: PathBuf,
    pub lock: LockName,
}
