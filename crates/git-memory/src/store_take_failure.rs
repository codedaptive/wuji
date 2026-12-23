use crate::store::Store;
use std::path::Path;
use wuji_types::GitError;

impl Store {
    pub(crate) fn take_failure(&mut self, method: &str, path: Option<&Path>) -> Option<GitError> {
        let i = self.failures.iter().position(|f| f.method == method && f.path.as_deref() == path)?;
        if self.failures[i].skip > 0 {
            self.failures[i].skip -= 1;
            return None;
        }
        Some(self.failures.remove(i).error)
    }
}
