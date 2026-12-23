use crate::{file_handle::FileHandle, GitMemory};
use std::sync::Arc;
use wuji_api::FileSystem;

impl GitMemory {
    pub fn with_files(mut self, files: Arc<dyn FileSystem + Send + Sync>) -> GitMemory {
        self.files = Some(FileHandle(files));
        self
    }
}
