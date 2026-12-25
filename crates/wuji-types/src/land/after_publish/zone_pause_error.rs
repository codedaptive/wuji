use crate::GuardError;
use std::path::PathBuf;
use crate::GitError;

#[derive(Debug)]
pub enum ZonePauseError {
    Git(GitError),
    Write(GuardError),
    Unencodable { path: PathBuf },
}
