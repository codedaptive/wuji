use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{ApplyOutcome, RenameError};

pub(crate) fn move_old_refs<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>,
) -> Result<Option<ApplyOutcome>, RenameError> {
    match log.lock().old_folder.clone() {
        Some(old) => Err(RenameError::FolderNotMoved { old }),
        None => Ok(None),
    }
}
