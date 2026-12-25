use std::path::Path;

use wuji_types::{FolderError, FolderMoveOutcome};

/// Moved is Ok; Refused is MoveRefused naming `folder` and the paths git said were in the way.
pub(crate) fn moved_or_refused(folder: &Path, outcome: FolderMoveOutcome) -> Result<(), FolderError> {
    match outcome {
        FolderMoveOutcome::Moved => Ok(()),
        FolderMoveOutcome::Refused(paths) => Err(FolderError::MoveRefused {
            path: folder.to_path_buf(),
            paths,
        }),
    }
}
