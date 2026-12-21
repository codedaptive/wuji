use crate::{GitError, TreeEntryError};

impl From<TreeEntryError> for GitError {
    fn from(error: TreeEntryError) -> GitError {
        match error {
            TreeEntryError::NotABlob { .. } => GitError::refusal(Vec::new(), error.to_string()),
            TreeEntryError::Git(error) => error,
        }
    }
}
