use crate::{failure::Failure, GitMemory};
use std::path::PathBuf;
use wuji_types::GitError;

impl GitMemory {
    pub fn fail_once_at(&self, method: &str, path: impl Into<PathBuf>, error: GitError) {
        self.lock().failures.push(Failure { method: method.to_owned(), path: Some(path.into()), skip: 0, error });
    }
}
