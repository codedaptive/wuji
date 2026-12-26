use crate::Memory;
use std::path::PathBuf;

impl Memory {
    pub fn refuse_listing(&self, path: impl Into<PathBuf>) {
        let mut state = self.lock();
        let path = path.into();
        let key = state.resolve(&path, true).unwrap_or(path);
        state.listing_refused.insert(key);
    }
}
