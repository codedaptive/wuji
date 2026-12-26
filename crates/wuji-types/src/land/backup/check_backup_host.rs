use crate::BackupError;

pub fn check_backup_host(host: &str) -> Result<(), BackupError> {
    if host.is_empty() || host.contains('/') {
        return Err(BackupError::BadHost(host.to_string()));
    }
    Ok(())
}
