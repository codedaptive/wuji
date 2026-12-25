use std::path::PathBuf;

use wuji_types::{FolderError, GitError};

#[derive(Debug)]
pub enum ContextError {
    NotARepository { dir: PathBuf, error: GitError },
    NotAFolder { toplevel: PathBuf },
    Git(GitError),
    Record(FolderError),
}
