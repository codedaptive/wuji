use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{LockName, LockRecord};

impl<'a, G: ?Sized + GitRefs + GitHistory> LogMemory<'a, G> {
    pub fn hold_lock(&self, name: &LockName, holder: LockRecord) {
        let mut state = self.lock();
        state.locks.retain(|(held, _)| held != name);
        state.locks.push((name.clone(), holder));
    }
}
