use std::path::PathBuf;

use crate::GitError;

#[derive(Debug)]
pub enum ChainError {
    Git(GitError),
    HooksDir { chain: PathBuf, hooks_dir: PathBuf },
}
