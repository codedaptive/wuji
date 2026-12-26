use wuji_types::{check_backup_host, BackupError};

pub(crate) fn backup_prefix(host: &str) -> Result<String, BackupError> {
    check_backup_host(host)?;
    Ok(format!("refs/wuji-backup/{host}/"))
}
