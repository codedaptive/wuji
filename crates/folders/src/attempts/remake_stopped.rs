use std::path::PathBuf;

use crate::make::FolderError;

#[derive(Debug)]
pub struct RemakeStopped {
    pub remade: Vec<PathBuf>,
    pub error: FolderError,
}
