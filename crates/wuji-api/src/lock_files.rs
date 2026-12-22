use std::path::PathBuf;
use wuji_types::LockError;

pub trait LockFiles {
    fn path(&self, name: &str) -> PathBuf;
    fn publish(&self, name: &str, text: &str) -> Result<bool, LockError>;
    fn read(&self, name: &str) -> Result<Option<String>, LockError>;
    fn remove(&self, name: &str) -> Result<bool, LockError>;
    fn list(&self) -> Result<Vec<String>, LockError>;
}
