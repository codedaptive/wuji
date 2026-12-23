use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};
use wuji_types::OplogError;

impl<'a, G: ?Sized + GitRefs + GitHistory> LogMemory<'a, G> {
    pub fn fail_once(&self, method: &str, error: OplogError) {
        self.lock().failures.push((method.into(), error));
    }
}
