use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};
use wuji_types::OplogError;

impl<'a, G: ?Sized + GitRefs + GitHistory> LogMemory<'a, G> {
    pub(crate) fn check_failure(&self, method: &str) -> Result<(), OplogError> {
        let mut state = self.lock();
        if let Some(index) = state.failures.iter().position(|(name, _)| name == method) {
            return Err(state.failures.remove(index).1);
        }
        Ok(())
    }
}
