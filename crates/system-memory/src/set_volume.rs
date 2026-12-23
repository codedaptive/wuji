use crate::Memory;
use std::path::Path;

impl Memory {
    pub fn set_volume(&self, folder: &Path, volume: u64) {
        self.lock().volumes.insert(folder.to_owned(), volume);
    }
}
