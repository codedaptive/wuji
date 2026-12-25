use std::path::Path;

use wuji_types::FolderError;

pub(crate) fn not_a_folder(path: &Path, reason: &str) -> FolderError {
    FolderError::NotAFolder {
        path: path.to_path_buf(),
        reason: reason.to_string(),
    }
}
