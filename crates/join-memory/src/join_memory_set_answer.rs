use crate::{JoinMemory, JoinMemoryAnswer};
use wuji_api::GitRefs;

impl<G: ?Sized + GitRefs> JoinMemory<'_, G> {
    pub fn set_answer(&self, answer: JoinMemoryAnswer) {
        self.lock().answers.push(answer);
    }
}
