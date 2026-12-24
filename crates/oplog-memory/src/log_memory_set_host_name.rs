use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};

impl<'a, G: ?Sized + GitRefs + GitHistory> LogMemory<'a, G> {
    pub fn set_host_name(&self, name: &str) {
        self.lock().host = name.into();
    }
}
