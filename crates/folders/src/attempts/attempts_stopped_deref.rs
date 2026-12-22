use super::AttemptsStopped;
use crate::make::FolderError;

impl std::ops::Deref for AttemptsStopped {
    type Target = FolderError;

    fn deref(&self) -> &FolderError {
        &self.refusal
    }
}
