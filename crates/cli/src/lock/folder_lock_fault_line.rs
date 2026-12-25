use folders::FolderError;
use wuji_types::{LockError, OplogError};

pub(crate) fn folder_lock_fault_line(error: &FolderError) -> Option<String> {
    let (FolderError::Lock(LockError::BadName(id)) | FolderError::Oplog(OplogError::Lock(LockError::BadName(id)))) =
        error
    else {
        return None;
    };
    Some(format!(
        "the folder id {id:?} cannot name a lock file: folders makes every id within the rule, so this is a \
         Wuji fault; nothing ran"
    ))
}
