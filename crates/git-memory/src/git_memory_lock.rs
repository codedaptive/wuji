use crate::{store::Store, GitMemory};
use std::sync::{MutexGuard, PoisonError};

impl GitMemory {
    pub(crate) fn lock(&self) -> MutexGuard<'_, Store> {
        self.store.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
