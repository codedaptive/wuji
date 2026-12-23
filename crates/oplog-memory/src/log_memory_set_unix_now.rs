use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};


impl<'a, G: ?Sized + GitRefs + GitHistory> LogMemory<'a, G> {
    pub fn set_unix_now(&self, seconds: u64) {
        self.lock().seconds = seconds;
    }
}
