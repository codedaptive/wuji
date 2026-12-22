use crate::{GitError, TreeWithPathsAnswerError};

impl From<TreeWithPathsAnswerError> for GitError {
    fn from(error: TreeWithPathsAnswerError) -> GitError {
        match error {
            TreeWithPathsAnswerError::Refused(refusal) => GitError::refusal(Vec::new(), refusal.to_string()),
            TreeWithPathsAnswerError::Unreadable { message } => GitError::refusal(Vec::new(), message),
            TreeWithPathsAnswerError::Git(error) => error,
        }
    }
}
