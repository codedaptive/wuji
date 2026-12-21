use crate::GitMemory;
use wuji_types::GitError;

impl GitMemory {
    pub fn fail_once(&self, method: &str, error: GitError) {
        self.lock().failures.push((method.to_owned(), error));
    }
}
