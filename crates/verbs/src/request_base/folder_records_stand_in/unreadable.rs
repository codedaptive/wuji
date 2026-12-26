use std::path::Path;

use wuji_types::{FolderError, RecordError};

pub(super) fn unreadable(git_dir: &Path, error: &RecordError) -> FolderError {
    FolderError::Record { path: git_dir.join("wuji-folder.json"), error: error.clone() }
}
