use super::{guards::Guards, TestFiles};
use std::sync::PoisonError;

impl TestFiles {
    pub(super) fn lock(&self) -> Guards<'_> {
        Guards {
            files: self.files.lock().unwrap_or_else(PoisonError::into_inner),
            dirs: self.dirs.lock().unwrap_or_else(PoisonError::into_inner),
            links: self.links.lock().unwrap_or_else(PoisonError::into_inner),
            clock: self.clock.lock().unwrap_or_else(PoisonError::into_inner),
            stamps: self.stamps.lock().unwrap_or_else(PoisonError::into_inner),
            marks: self.marks.lock().unwrap_or_else(PoisonError::into_inner),
            unreadable: self.unreadable.lock().unwrap_or_else(PoisonError::into_inner),
        }
    }
}
