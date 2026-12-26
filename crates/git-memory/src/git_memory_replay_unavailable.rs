use crate::GitMemory;

impl GitMemory {
    pub fn replay_unavailable(&self) {
        self.lock().replay_unavailable = true;
    }
}
