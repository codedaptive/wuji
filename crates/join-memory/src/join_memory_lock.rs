use crate::join_state::JoinState;
use crate::JoinMemory;
use std::sync::{MutexGuard, PoisonError};
use wuji_api::GitRefs;

impl<G: ?Sized + GitRefs> JoinMemory<'_, G> {
    pub(crate) fn lock(&self) -> MutexGuard<'_, JoinState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
