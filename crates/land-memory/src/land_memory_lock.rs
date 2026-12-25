use crate::land_state::LandState;
use crate::LandMemory;
use std::sync::{MutexGuard, PoisonError};

impl LandMemory {
    pub(crate) fn lock(&self) -> MutexGuard<'_, LandState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
