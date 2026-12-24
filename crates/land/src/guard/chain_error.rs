use std::path::PathBuf;

use wuji_types::GitError;

#[derive(Debug)]
pub enum ChainError {
    Git(GitError),
    HooksDir { chain: PathBuf, hooks_dir: PathBuf },
}
