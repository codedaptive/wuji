use super::TestFiles;
use crate::GitMemory;
use std::path::Path;
use std::sync::Arc;
use wuji_api::FileSystem;

impl TestFiles {
    pub(crate) fn repo() -> (GitMemory, Arc<Self>) {
        let files = Arc::new(Self::default());
        let top = if cfg!(windows) { r"C:\repo" } else { "/repo" };
        files.create_dir_all(Path::new(top)).unwrap();
        (GitMemory::new(top).with_files(files.clone()), files)
    }
}
