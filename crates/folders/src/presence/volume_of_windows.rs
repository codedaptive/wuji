//! volume_of on Windows: the volume serial number of a path, from GetFileInformationByHandle.
//! `unsafe` because it is an FFI call into the Windows API; the SAFETY note at the call says what holds.
//! No unit test: it asks a real volume. Covered by the ZITs in tests/folders/presence.rs.

use std::fs::OpenOptions;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::Path;

use windows_sys::Win32::Storage::FileSystem::{
    GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
};

/// The path is opened with no access asked, FILE_FLAG_BACKUP_SEMANTICS, which a folder needs to be opened at all,
/// and FILE_FLAG_OPEN_REPARSE_POINT, so a symlink or junction answers with its own volume, not its target's, as lstat
/// does on Unix; std closes the handle when `file` drops.
pub(crate) fn volume_of(path: &Path) -> std::io::Result<u64> {
    let file = OpenOptions::new()
        .access_mode(0)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: the handle is open for the whole call, since `file` outlives it; `info` is a valid
    // BY_HANDLE_FILE_INFORMATION the call writes.
    let ok = unsafe { GetFileInformationByHandle(file.as_raw_handle() as _, &mut info) };
    if ok == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(u64::from(info.dwVolumeSerialNumber))
}
