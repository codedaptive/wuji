use std::io;
use std::path::Path;

pub(crate) fn free_bytes(path: &Path) -> io::Result<u64> {
    if path.as_os_str().as_encoded_bytes().contains(&0) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    #[cfg(target_os = "macos")]
    { super::volume_available_capacity::volume_available_capacity(path).map_err(io::Error::other) }
    #[cfg(windows)]
    { super::free_bytes_available_to_caller::free_bytes_available_to_caller(path) }
    #[cfg(all(unix, not(target_os = "macos")))]
    { super::statvfs_free_bytes::statvfs_free_bytes(path) }
}
