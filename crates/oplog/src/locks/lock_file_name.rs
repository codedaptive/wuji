use super::{LockError, LockName};

const MAX_NAME_BYTES: usize = 100;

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

fn folder_id_is_valid(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_NAME_BYTES
        && !matches!(id, "." | "..")
        && id.chars().all(|c| c.is_ascii() && !c.is_ascii_control() && !matches!(c, '/' | '\\'))
}

fn zone_is_valid(zone: &str) -> bool {
    !zone.is_empty()
        && zone.len() <= MAX_NAME_BYTES
        && !zone.starts_with('.')
        && zone
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}
