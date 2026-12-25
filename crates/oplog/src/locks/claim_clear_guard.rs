use super::file_name::file_name;
use super::judged_lock::JudgedLock;
use super::read_lock_file::read_lock_file;
use super::same_lock_file::same_lock_file;
use super::takeover_guard::TakeoverGuard;
use super::write_new_lock_file::write_new_lock_file;
use wuji_types::{LockError, LockRecord};
use std::path::Path;
use wuji_api::LockFiles;

pub(super) fn claim_clear_guard<'a>(
    files: &'a dyn LockFiles,
    judged: &JudgedLock,
    path: &'a Path,
    me: &LockRecord,
    claims: &mut Vec<Option<TakeoverGuard<'a>>>,
) -> Result<Option<TakeoverGuard<'a>>, LockError> {
    let name = file_name(path)?;
    let listed = files.list()?;
    for (dead, _) in &judged.dead {
        if same_lock_file(files, &listed, dead, name)? {
            return Ok(None);
        }
    }
    if write_new_lock_file(files, path, me)? {
        return Ok(Some(TakeoverGuard(files, name)));
    }
    claims.clear();
    Err(match read_lock_file(files, path)? {
        Some(holder) => LockError::TakeoverInProgress {
            path: path.to_owned(), holder, removed_guards: vec![],
        },
        None => LockError::Contended { path: judged.path.clone(), removed_guards: vec![] },
    })
}
