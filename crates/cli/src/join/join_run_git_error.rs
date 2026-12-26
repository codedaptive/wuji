use wuji_types::{GitError, JoinError, JoinRunError, OplogError};

pub(crate) fn join_run_git_error(error: &JoinRunError) -> Option<&GitError> {
    match error {
        JoinRunError::Git(git)
        | JoinRunError::Replay(JoinError::Git(git))
        | JoinRunError::Oplog(OplogError::Git(git)) => Some(git),
        _ => None,
    }
}
