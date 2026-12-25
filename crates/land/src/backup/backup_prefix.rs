//! backup_prefix: the remote namespace one host's backup lives under. backup_prefix_tests cover it.

use wuji_types::BackupError;

pub(crate) fn backup_prefix(host: &str) -> Result<String, BackupError> {
    if host.is_empty() || host.contains('/') {
        return Err(BackupError::BadHost(host.to_string()));
    }
    Ok(format!("refs/wuji-backup/{host}/"))
}
