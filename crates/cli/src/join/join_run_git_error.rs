use wuji_types::{GitError, JoinError, JoinRunError};

pub(crate) fn join_run_git_error(error: &JoinRunError) -> Option<&GitError> {
    match error {
        JoinRunError::Git(git) | JoinRunError::Replay(JoinError::Git(git)) => Some(git),
        _ => None,
    }
}
