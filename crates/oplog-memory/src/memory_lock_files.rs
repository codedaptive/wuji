use crate::Memory;
use std::collections::BTreeMap;

impl Memory {
    pub fn lock_files(&self) -> BTreeMap<String, String> {
        self.lock().locks.clone()
    }
}
