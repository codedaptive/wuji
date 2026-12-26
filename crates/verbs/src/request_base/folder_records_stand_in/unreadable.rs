use std::path::Path;

use wuji_types::{FolderError, RecordError};

pub(super) fn unreadable(path: &Path, error: &RecordError) -> FolderError {
    FolderError::Record { path: path.to_path_buf(), error: error.clone() }
}
