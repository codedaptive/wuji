use crate::Memory;
use std::path::Path;

impl Memory {
    pub fn vanish_before_remove(&self, path: &Path) {
        self.lock().vanish.insert(path.to_owned());
    }
}
