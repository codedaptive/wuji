use crate::GitMemory;

impl GitMemory {
    pub fn make_bare(&self) {
        self.lock().bare = true;
    }
}
