use crate::{failure::Failure, GitMemory};
use wuji_types::GitError;

impl GitMemory {
    pub fn fail_once_after(&self, method: &str, skip: usize, error: GitError) {
        self.lock().failures.push(Failure { method: method.to_owned(), path: None, skip, error });
    }
}
