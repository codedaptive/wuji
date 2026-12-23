use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};
use wuji_types::LockError;

impl<'a, G: ?Sized + GitRefs + GitHistory> LogMemory<'a, G> {
    pub fn fail_release_once(&self, error: LockError) {
        self.lock().release_fault = Some(error);
    }
}
