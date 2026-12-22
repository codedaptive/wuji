use crate::Memory;
use std::collections::btree_map::Entry;
use std::path::PathBuf;
use wuji_api::LockFiles;
use wuji_types::LockError;

impl LockFiles for Memory {
    fn path(&self, name: &str) -> PathBuf {
        self.locks_path.join(name)
    }

    fn publish(&self, name: &str, text: &str) -> Result<bool, LockError> {
        let mut state = self.lock();
        if let Some(error) = state.faults.publish.take() {
            return Err(error);
        }
        let Entry::Vacant(slot) = state.locks.entry(name.into()) else {
            return Ok(false);
        };
        slot.insert(text.into());
        Ok(true)
    }

    fn read(&self, name: &str) -> Result<Option<String>, LockError> {
        let mut state = self.lock();
        if let Some(error) = state.faults.lock_read.take() {
            return Err(error);
        }
        Ok(state.locks.get(name).cloned())
    }

    fn remove(&self, name: &str) -> Result<bool, LockError> {
        let mut state = self.lock();
        if let Some(error) = state.faults.remove.take() {
            return Err(error);
        }
        Ok(state.locks.remove(name).is_some())
    }

    fn list(&self) -> Result<Vec<String>, LockError> {
        let mut state = self.lock();
        if let Some(error) = state.faults.list.take() {
            return Err(error);
        }
        Ok(state.locks.keys().cloned().collect())
    }
}
