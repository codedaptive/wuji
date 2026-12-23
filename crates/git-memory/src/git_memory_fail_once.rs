use crate::{failure::Failure, GitMemory};
use wuji_types::GitError;

impl GitMemory {
    pub fn fail_once(&self, method: &str, error: GitError) {
        self.lock().failures.push(Failure { method: method.to_owned(), path: None, skip: 0, error });
    }
}
