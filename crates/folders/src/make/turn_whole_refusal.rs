//! The refusal for turning a sparse folder whole in place.

use std::path::Path;

use super::FolderError;
use crate::plan::PlanError;

/// Plan, naming `folder`: a sparse folder whose paths gain "." is not turned whole in place until gitio has
/// sparse_off, which keeps every local edit (SPEC-folders, "`.` is the whole tree"); the caller refuses before it
/// changes anything.
pub(crate) fn turn_whole_refusal(folder: &Path) -> FolderError {
    FolderError::Plan(PlanError {
        reason: format!(
            "{} is sparse: a sparse folder is not turned whole in place (its paths gaining \".\") until gitio has \
             sparse_off; nothing was changed",
            folder.display()
        ),
    })
}
