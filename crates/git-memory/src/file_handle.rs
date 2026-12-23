use std::{fmt, sync::Arc};
use wuji_api::FileSystem;

pub(crate) struct FileHandle(pub(crate) Arc<dyn FileSystem + Send + Sync>);

impl Clone for FileHandle {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl fmt::Debug for FileHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileHandle")
    }
}
