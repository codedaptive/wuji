use crate::Memory;
use std::io::ErrorKind;
use std::path::PathBuf;

impl Memory {
    pub fn fail_entry_at(&self, path: impl Into<PathBuf>, kind: ErrorKind) {
        self.lock().entry_failures.insert(path.into(), kind);
    }
}
