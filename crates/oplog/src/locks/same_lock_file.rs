use wuji_types::LockError;
use wuji_api::LockFiles;

pub(super) fn same_lock_file(
    files: &dyn LockFiles, listed: &[String], file: &str, spelled: &str,
) -> Result<bool, LockError> {
    if file == spelled {
        return Ok(true);
    }
    if !file.eq_ignore_ascii_case(spelled) || listed.iter().any(|name| name == spelled) {
        return Ok(false);
    }
    Ok(files.read(spelled)?.is_some())
}
