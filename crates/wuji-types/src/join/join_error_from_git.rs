use crate::{GitError, JoinError};

impl From<GitError> for JoinError {
    fn from(error: GitError) -> JoinError {
        JoinError::Git(error)
    }
}
