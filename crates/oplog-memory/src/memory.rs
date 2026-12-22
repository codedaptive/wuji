use crate::state::State;
use std::path::PathBuf;
use std::sync::Mutex;

pub struct Memory {
    pub(crate) log_path: PathBuf,
    pub(crate) locks_path: PathBuf,
    pub(crate) state: Mutex<State>,
}
