use crate::Memory;
use std::path::Path;

impl Memory {
    pub fn vanish_after_list(&self, path: &Path) {
        self.lock().vanish_after_list.insert(path.to_owned());
    }
}
