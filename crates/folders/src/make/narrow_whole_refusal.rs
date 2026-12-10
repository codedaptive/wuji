//! The refusal for narrowing a whole folder to a sparse cone.

use std::path::Path;

use super::FolderError;
use crate::plan::PlanError;

/// Plan, naming `folder`: a whole folder is not narrowed to a cone without "." while whole-ness is read from the
/// record, since narrow_waiting writes no record and the record's "." keeps the folder whole (SPEC-folders, "`.` is the whole
/// tree"); set_zone_paths_waiting, which writes the record, may make it sparse. The caller refuses before it changes anything.
pub(crate) fn narrow_whole_refusal(folder: &Path) -> FolderError {
    FolderError::Plan(PlanError {
        reason: format!(
            "{} is whole: narrow does not make a whole folder sparse, since it writes no record and the record's \".\" \
             makes the folder whole; set_zone_paths, which writes it, may; nothing was changed",
            folder.display()
        ),
    })
}
