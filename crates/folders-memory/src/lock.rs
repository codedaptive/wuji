use crate::folders_state::FoldersState;
use crate::FoldersMemory;
use std::sync::{MutexGuard, PoisonError};

impl FoldersMemory {
    pub(crate) fn lock(&self) -> MutexGuard<'_, FoldersState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
