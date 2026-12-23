use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};
use crate::log_state::LogState;
use std::sync::{MutexGuard, PoisonError};

impl<'a, G: ?Sized + GitRefs + GitHistory> LogMemory<'a, G> {
    pub(crate) fn lock(&self) -> MutexGuard<'_, LogState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
