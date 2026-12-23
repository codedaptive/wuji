use crate::Memory;
use std::path::Path;

impl Memory {
    pub fn vanish_before_read(&self, path: &Path, nth: usize) {
        self.lock().vanish_before_read.insert(path.to_owned(), nth);
    }
}
