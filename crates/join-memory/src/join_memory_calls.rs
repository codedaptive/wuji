use crate::{JoinCall, JoinMemory};
use wuji_api::GitRefs;

impl<G: ?Sized + GitRefs> JoinMemory<'_, G> {
    pub fn calls(&self) -> Vec<JoinCall> {
        self.lock().calls.clone()
    }
}
