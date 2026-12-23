use crate::{store::Store, GitMemory};
use std::sync::MutexGuard;
use wuji_types::GitError;

impl GitMemory {
    pub(crate) fn begin(&self, method: &str) -> Result<MutexGuard<'_, Store>, GitError> {
        let mut store = self.lock();
        store.apply_ref_move(method);
        match store.take_failure(method, None) {
            Some(error) => Err(error),
            None => Ok(store),
        }
    }
}
