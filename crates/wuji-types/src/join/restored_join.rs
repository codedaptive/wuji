use crate::PausedJoin;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RestoredJoin {
    Restored { state: PathBuf, paused: PausedJoin },
    AlreadyRestored { state: PathBuf, paused: PausedJoin },
}
