use std::io::{self, ErrorKind, Write};
use std::path::Path;

use tempfile::NamedTempFile;

pub fn install_merge_toml(target: &Path, bytes: &[u8]) -> io::Result<Option<io::Error>> {
    let folder = target.parent().ok_or(ErrorKind::InvalidInput)?;
    std::fs::create_dir_all(folder)?;
    let mut temporary = NamedTempFile::new_in(folder)?;
    temporary.write_all(bytes)?;
    temporary.as_file().sync_all()?;
    let Err(failure) = temporary.persist_noclobber(target) else {
        return Ok(None);
    };
    let kind = failure.error.kind();
    let occupied = matches!(kind, ErrorKind::AlreadyExists | ErrorKind::IsADirectory | ErrorKind::DirectoryNotEmpty)
        || (cfg!(windows) && kind == ErrorKind::PermissionDenied && target.symlink_metadata().is_ok());
    if occupied {
        Ok(Some(failure.error))
    } else {
        Err(failure.error)
    }
}
