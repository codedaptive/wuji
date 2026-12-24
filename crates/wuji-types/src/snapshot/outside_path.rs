use crate::CommitPathsError;
use std::path::{Component, Path};

pub fn outside_path(path: &Path) -> Option<CommitPathsError> {
    if path.has_root() {
        return Some(CommitPathsError::Absolute { path: path.to_path_buf() });
    }
    if path.components().any(|part| part == Component::ParentDir) {
        return Some(CommitPathsError::ParentPart { path: path.to_path_buf() });
    }
    None
}
