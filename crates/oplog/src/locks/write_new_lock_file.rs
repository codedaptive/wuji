use std::path::Path;
use wuji_api::LockFiles;
use super::file_name::file_name;
use wuji_types::{LockError, LockRecord};
use super::encode_lock_record;

pub(crate) fn write_new_lock_file(files: &dyn LockFiles, path: &Path, record: &LockRecord) -> Result<bool, LockError> {
    files.publish(file_name(path)?, &encode_lock_record(record)?)
}
