use std::io;
use std::path::PathBuf;

#[cfg(unix)]
pub fn link_target_path(target: &[u8]) -> io::Result<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    Ok(std::ffi::OsStr::from_bytes(target).into())
}

#[cfg(not(unix))]
pub fn link_target_path(target: &[u8]) -> io::Result<PathBuf> {
    let target = std::str::from_utf8(target).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    Ok(target.replace('/', "\\").into())
}
