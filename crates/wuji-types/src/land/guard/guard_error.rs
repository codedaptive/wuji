use std::path::PathBuf;

use crate::GitError;

#[derive(Debug)]
pub enum GuardError {
    Git(GitError),
    Io { path: PathBuf, error: std::io::Error },
    ForeignHook { path: PathBuf },
    BadConfig { path: PathBuf, why: String },
}
