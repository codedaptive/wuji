use crate::LogMemory;
use std::path::PathBuf;
use wuji_api::{GitHistory, GitRefs};

impl<G: ?Sized + GitRefs + GitHistory> LogMemory<'_, G> {
    pub fn set_old_folder(&self, old: Option<PathBuf>) {
        self.lock().old_folder = old;
    }
}
