use wuji_types::LockError;
use oplog_memory::Memory;
use std::path::PathBuf;
use wuji_api::LockFiles;

pub(super) struct Folding<'a>(pub(super) &'a Memory);

impl Folding<'_> {
    fn spelled(&self, name: &str) -> String {
        self.0.lock_files().into_keys().find(|key| key.eq_ignore_ascii_case(name))
            .unwrap_or_else(|| name.to_owned())
    }
}

impl LockFiles for Folding<'_> {
    fn path(&self, name: &str) -> PathBuf { self.0.path(&self.spelled(name)) }
    fn list(&self) -> Result<Vec<String>, LockError> { self.0.list() }
    fn remove(&self, name: &str) -> Result<bool, LockError> { self.0.remove(&self.spelled(name)) }
    fn read(&self, name: &str) -> Result<Option<String>, LockError> { self.0.read(&self.spelled(name)) }
    fn publish(&self, name: &str, text: &str) -> Result<bool, LockError> {
        self.0.publish(&self.spelled(name), text)
    }
}
