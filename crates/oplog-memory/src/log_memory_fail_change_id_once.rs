use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};
use wuji_types::ChangeIdError;

impl<'a, G: ?Sized + GitRefs + GitHistory> LogMemory<'a, G> {
    pub fn fail_change_id_once(&self, error: ChangeIdError) {
        self.lock().change_id_fault = Some(error);
    }
}
