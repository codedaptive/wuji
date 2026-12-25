use wuji_types::{FolderError, PlanError};

pub(super) fn refused(reason: String) -> FolderError {
    FolderError::Plan(PlanError { reason })
}
