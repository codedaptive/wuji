use std::path::Path;
use wuji_api::LockFiles;
use super::file_name::file_name;
use wuji_types::{LockError, LockRecord};
use super::decode_lock_record;

pub(crate) fn read_lock_file(files: &dyn LockFiles, path: &Path) -> Result<Option<LockRecord>, LockError> {
    let Some(text) = files.read(file_name(path)?)? else { return Ok(None) };
    match decode_lock_record(&text) {
        Ok(record) => Ok(Some(record)),
        Err(LockError::Malformed { reason, .. }) => Err(LockError::Malformed {
            path: Some(path.to_path_buf()),
            reason,
            removed_guards: Vec::new(),
        }),
        Err(other) => Err(other),
    }
}
