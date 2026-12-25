use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{LockError, LockName};

impl<'a, G: ?Sized + GitRefs + GitHistory> LogMemory<'a, G> {
    pub fn fail_release_once(&self, name: LockName, error: LockError) {
        let mut state = self.lock();
        match state.release_faults.iter_mut().find(|(held, _)| *held == name) {
            Some(entry) => entry.1 = error,
            None => state.release_faults.push((name, error)),
        }
    }
}
