use crate::guard::GuardError;
use std::path::PathBuf;
use wuji_types::GitError;

#[derive(Debug)]
pub enum ZonePauseError {
    Git(GitError),
    Write(GuardError),
    Unencodable { path: PathBuf },
}
