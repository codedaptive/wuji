use crate::{store::Store, GitMemory};
use std::sync::MutexGuard;
use wuji_types::GitError;

impl GitMemory {
    pub(crate) fn begin(&self, method: &str) -> Result<MutexGuard<'_, Store>, GitError> {
        let mut store = self.lock();
        if let Some(i) = store.failures.iter().position(|(name, _)| name == method) {
            return Err(store.failures.remove(i).1);
        }
        Ok(store)
    }
}
