use crate::GitMemory;
use wuji_types::HookedCommitRefusal;

impl GitMemory {
    pub fn refuse_commit(&self, refusal: HookedCommitRefusal) {
        self.lock().commit_refusal = Some(refusal);
    }
}
