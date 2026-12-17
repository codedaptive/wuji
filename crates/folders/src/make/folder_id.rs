use std::path::Path;

use super::FolderError;

pub(crate) fn folder_id(admin_dir: &Path) -> Result<String, FolderError> {
    admin_dir
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_owned)
        .ok_or_else(|| FolderError::NotAFolder {
            path: admin_dir.to_path_buf(),
            reason: "the worktree admin directory has no UTF-8 name".to_string(),
        })
}
