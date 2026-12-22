use std::path::Path;
use wuji_types::OplogError;

pub trait OpLogFile {
    fn path(&self) -> &Path;
    fn read(&self) -> Result<Option<Vec<u8>>, OplogError>;
    fn read_back(&self, visit: &mut dyn FnMut(&[u8]) -> bool) -> Result<(), OplogError>;
    fn append(&self, record: &[u8]) -> Result<(), OplogError>;
}
