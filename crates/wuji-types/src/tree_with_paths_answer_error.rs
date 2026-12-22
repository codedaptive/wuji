use crate::{GitError, TreeWithPathsRefusal};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeWithPathsAnswerError {
    Refused(TreeWithPathsRefusal),
    Unreadable { message: String },
    Git(GitError),
}

impl std::error::Error for TreeWithPathsAnswerError {}
