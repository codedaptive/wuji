use super::FolderError;

impl std::error::Error for FolderError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FolderError::Plan(e) => Some(e),
            FolderError::Record { error, .. } => Some(error),
            FolderError::Git(e) => Some(e),
            FolderError::Oplog(e) => Some(e),
            FolderError::Lock(e) => Some(e),
            FolderError::BelowFloor(e) => Some(e),
            FolderError::Io { source, .. } => Some(source),
            FolderError::DiskProbe { .. }
            | FolderError::DifferentFolder { .. }
            | FolderError::NotAFolder { .. }
            | FolderError::RemovedMeanwhile { .. }
            | FolderError::BranchCheckedOut { .. }
            | FolderError::BranchExists { .. }
            | FolderError::ZoneBranchMissing { .. }
            | FolderError::ParentMissing { .. }
            | FolderError::CheckoutFolder { .. }
            | FolderError::RequestBranchMissing { .. }
            | FolderError::AttemptMissing { .. }
            | FolderError::AttemptsUnsaved { .. }
            | FolderError::AttemptsRemain { .. }
            | FolderError::OrphanAttempt { .. }
            | FolderError::OrphanWithoutSnapshot { .. }
            | FolderError::RequestMovedOn { .. }
            | FolderError::AttemptFolder { .. }
            | FolderError::NotSaved { .. }
            | FolderError::MoveRefused { .. }
            | FolderError::BranchElsewhere { .. }
            | FolderError::NotRemovedUnsaved { .. }
            | FolderError::NotJoined { .. }
            | FolderError::NotOnParent { .. }
            | FolderError::PartlyRemoved { .. }
            | FolderError::ZoneFolder { .. }
            | FolderError::RefMoved { .. }
            | FolderError::AttemptRefsLeft { .. }
            | FolderError::RemovedRefsLeft { .. }
            | FolderError::ExtraRefRefused { .. }
            | FolderError::FolderUnreachable { .. }
            | FolderError::StepRefused { .. } => None,
        }
    }
}
