use wuji_types::{folder_id_is_valid, zone_is_valid, LockName};
use super::LockError;

pub(crate) fn lock_file_name(name: &LockName) -> Result<String, LockError> {
    match name {
        LockName::Land => Ok("land.lock".to_string()),
        LockName::Rename => Ok("rename.lock".to_string()),
        LockName::Folders => Ok("folders.lock".to_string()),
        LockName::Oplog => Ok("oplog.lock".to_string()),
        LockName::Join(zone) if zone_is_valid(zone) => Ok(format!("join-{zone}.lock")),
        LockName::Join(zone) => Err(LockError::BadName(zone.clone())),
        LockName::Folder(id) if folder_id_is_valid(id) => Ok(format!("folder-{id}.lock")),
        LockName::Folder(id) => Err(LockError::BadName(id.clone())),
    }
}
