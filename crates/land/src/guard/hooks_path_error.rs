use std::path::PathBuf;

use wuji_types::{ConfigScope, GitError};

#[derive(Debug)]
pub enum HooksPathError {
    Git(GitError),
    Relative { value: PathBuf },
    Shared { value: PathBuf, scope: ConfigScope, origin: PathBuf, folder: PathBuf },
}
