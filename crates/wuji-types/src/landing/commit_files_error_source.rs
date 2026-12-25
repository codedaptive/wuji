use crate::CommitFilesError;

impl std::error::Error for CommitFilesError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CommitFilesError::Paths(e) => Some(e),
            CommitFilesError::Land(e) => Some(e),
            CommitFilesError::NotLanding | CommitFilesError::NotLanded { .. } | CommitFilesError::FolderOffTip { .. } => {
                None
            }
        }
    }
}
