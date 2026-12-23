use crate::{ChangeIdError, GitError};

#[derive(Debug)]
pub enum WujiTrailerError {
    Git(GitError),
    ChangeId(ChangeIdError),
}
