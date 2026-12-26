use crate::GitError;
use std::path::Path;

impl GitError {
    pub fn no_folder(folder: &Path) -> GitError {
        GitError::refusal(Vec::new(), format!("no folder at {}", folder.to_string_lossy()))
    }
}
