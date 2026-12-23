use crate::{store::Store, GitMemory};
use std::path::Path;
use std::sync::MutexGuard;
use wuji_types::GitError;

impl GitMemory {
    pub(crate) fn begin_at(&self, method: &str, path: &Path) -> Result<MutexGuard<'_, Store>, GitError> {
        let mut store = self.begin(method)?;
        match store.take_failure(method, Some(path)) {
            Some(error) => Err(error),
            None => Ok(store),
        }
    }
}
