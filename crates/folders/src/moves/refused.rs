use crate::plan::PlanError;
use crate::FolderError;

pub(super) fn refused(reason: String) -> FolderError {
    FolderError::Plan(PlanError { reason })
}
