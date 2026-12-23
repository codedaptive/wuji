mod block_bytes;
#[cfg(test)]
mod block_bytes_tests;
mod free_bytes;
#[cfg(windows)]
mod free_bytes_available_to_caller;
#[cfg(all(unix, not(target_os = "macos")))]
mod statvfs_free_bytes;
#[cfg(target_os = "macos")]
mod volume_available_capacity;
#[cfg(unix)]
mod volume_of_unix;
#[cfg(windows)]
mod volume_of_windows;

#[cfg(any(test, all(unix, not(target_os = "macos"))))]
use block_bytes::block_bytes;
pub(crate) use free_bytes::free_bytes;
#[cfg(unix)]
pub(crate) use volume_of_unix::volume_of;
#[cfg(windows)]
pub(crate) use volume_of_windows::volume_of;
