use crate::JoinError;
use wuji_types::GitError;

impl From<GitError> for JoinError {
    fn from(error: GitError) -> JoinError {
        JoinError::Git(error)
    }
}
