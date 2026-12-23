use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};
use crate::intent::intent;
use wuji_types::Op;

impl<'a, G: ?Sized + GitRefs + GitHistory> LogMemory<'a, G> {
    pub fn set_open_intent(&self, op: &Op, values: &[(String, String)]) {
        self.lock().records.push(intent(op, values));
    }
}
