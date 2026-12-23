use std::ffi::CString;
use std::io;
use std::mem::MaybeUninit;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use super::block_bytes;

#[allow(clippy::useless_conversion)]
pub(crate) fn statvfs_free_bytes(path: &Path) -> io::Result<u64> {
    let c_path = CString::new(path.as_os_str().as_bytes())?;
    let mut stat = MaybeUninit::<libc::statvfs>::zeroed();
    // SAFETY: `c_path` is a valid NUL-terminated string that outlives the call, and `stat` points to writable memory
    // the size of a statvfs.
    if unsafe { libc::statvfs(c_path.as_ptr(), stat.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: every field of `stat` started as zero, which is a valid statvfs (its fields are all integers), and an
    // answer of 0 means statvfs wrote the fields POSIX defines.
    let stat = unsafe { stat.assume_init() };
    Ok(block_bytes(u64::from(stat.f_bavail), u64::from(stat.f_frsize)))
}
