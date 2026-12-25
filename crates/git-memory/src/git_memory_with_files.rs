use crate::{file_handle::FileHandle, GitMemory};
use std::sync::Arc;
use wuji_api::FileSystem;

impl GitMemory {
    pub fn with_files(mut self, files: Arc<dyn FileSystem + Send + Sync>) -> GitMemory {
        let real = files.realpath_forgiving(&self.top);
        {
            let mut store = self.lock();
            if let Some(state) = store.folders.remove(&self.top) {
                store.folders.insert(real.clone(), state);
            }
        }
        self.top = real;
        self.folder = files.realpath_forgiving(&self.folder);
        self.files = Some(FileHandle(files));
        self
    }
}
