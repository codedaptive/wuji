use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

pub(crate) fn open_new(path: &Path, mode: Option<u32>) -> io::Result<File> {
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    if let Some(mode) = mode {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(mode);
    }
    #[cfg(not(unix))]
    let _ = mode;
    let opened = options.write(true).create_new(true).open(path);
    #[cfg(windows)]
    if matches!(&opened, Err(e) if e.kind() == io::ErrorKind::PermissionDenied)
        && path.symlink_metadata().is_ok()
    {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    opened
}
