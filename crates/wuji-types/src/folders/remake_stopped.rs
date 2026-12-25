use std::path::PathBuf;

use super::FolderError;

#[derive(Debug)]
pub struct RemakeStopped {
    pub remade: Vec<PathBuf>,
    pub error: FolderError,
}
