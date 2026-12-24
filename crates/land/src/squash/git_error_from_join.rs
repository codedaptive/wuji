use wuji_types::{GitError, JoinError};

pub(crate) fn git_error_from_join(error: JoinError) -> GitError {
    match error {
        JoinError::Git(error) => error,
        other => GitError { args: Vec::new(), code: None, stderr: other.to_string() },
    }
}
