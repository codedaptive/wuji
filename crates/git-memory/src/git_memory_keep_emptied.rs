use crate::GitMemory;

impl GitMemory {
    pub fn keep_emptied(&self) {
        self.lock().keep_emptied = true;
    }
}
