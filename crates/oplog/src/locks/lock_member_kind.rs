use super::classify_lock_file::classify_lock_file;
use super::lock_file_kind::LockFileKind;
use super::same_lock_file::same_lock_file;
use wuji_types::LockError;
use wuji_api::LockFiles;

pub(super) fn lock_member_kind(
    files: &dyn LockFiles, listed: &[String], file: &str, lock: &str,
) -> Result<Option<LockFileKind>, LockError> {
    let Some((base, kind)) = classify_lock_file(file) else { return Ok(None) };
    let spelled = format!("{lock}{}", &file[base.len()..]);
    Ok(same_lock_file(files, listed, file, &spelled)?.then_some(kind))
}
