use crate::GitError;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IndexTreeError {
    Unmerged { paths: Vec<PathBuf> },
    Git(GitError),
}

impl std::error::Error for IndexTreeError {}
