use std::path::Path;
use wuji_api::LockFiles;
use super::file_name::file_name;
use super::read_lock_file::read_lock_file;
use wuji_types::{LockError, LockRecord};

pub(super) fn remove_stale_lock(files: &dyn LockFiles, path: &Path, stale: &LockRecord) -> Result<bool, LockError> {
    match read_lock_file(files, path)? {
        None => return Ok(false),
        Some(current) if current != *stale => return Err(LockError::Held {
            path: path.to_path_buf(),
            holder: current,
            removed_guards: Vec::new(),
        }),
        Some(_) => {}
    }
    files.remove(file_name(path)?)?;
    Ok(true)
}
