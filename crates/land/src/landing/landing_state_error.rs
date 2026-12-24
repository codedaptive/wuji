use std::io;
use std::path::PathBuf;
use wuji_types::GitError;

#[derive(Debug)]
pub enum LandingStateError {
    Git { path: PathBuf, source: GitError },
    Read { path: PathBuf, source: io::Error },
    Corrupt { path: PathBuf, reason: String },
    Write { path: PathBuf, source: io::Error },
    Remove { path: PathBuf, source: io::Error },
}
