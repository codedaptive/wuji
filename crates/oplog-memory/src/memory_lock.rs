use crate::state::State;
use crate::Memory;
use std::sync::{MutexGuard, PoisonError};

impl Memory {
    pub(crate) fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
