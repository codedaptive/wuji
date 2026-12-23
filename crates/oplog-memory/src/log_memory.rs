use crate::log_state::LogState;
use std::sync::Mutex;
use wuji_api::{GitAll, GitHistory, GitRefs};

pub struct LogMemory<'a, G: ?Sized + GitRefs + GitHistory = dyn GitAll> {
    pub(crate) git: &'a G,
    pub(crate) state: Mutex<LogState>,
}
