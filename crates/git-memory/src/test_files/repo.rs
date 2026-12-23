use super::TestFiles;
use crate::GitMemory;
use std::sync::Arc;

impl TestFiles {
    pub(crate) fn repo() -> (GitMemory, Arc<Self>) {
        let files = Arc::new(Self::default());
        let top = if cfg!(windows) { r"C:\repo" } else { "/repo" };
        (GitMemory::new(top).with_files(files.clone()), files)
    }
}
