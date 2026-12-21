use crate::GitError;
use std::path::{Path, MAIN_SEPARATOR};

pub fn path_text(path: &Path) -> Result<String, GitError> {
    path.to_str()
        .map(|text| text.replace(MAIN_SEPARATOR, "/"))
        .ok_or_else(|| GitError::refusal(Vec::new(), format!("not a UTF-8 path: {path:?}")))
}
