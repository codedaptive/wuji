use crate::RenameError;

impl std::error::Error for RenameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            RenameError::Io { source, .. } => Some(source),
            RenameError::Lock(e) => Some(e),
            RenameError::Oplog(e) => Some(e),
            RenameError::BothFolders { .. } | RenameError::FolderNotMoved { .. } => None,
        }
    }
}
