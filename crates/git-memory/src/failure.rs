use std::path::PathBuf;
use wuji_types::GitError;

#[derive(Debug)]
pub(crate) struct Failure {
    pub method: String,
    pub path: Option<PathBuf>,
    pub skip: usize,
    pub error: GitError,
}
