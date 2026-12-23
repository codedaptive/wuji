use crate::optional::optional;
use std::fs;
use std::io;
use std::path::Path;

pub(crate) fn remove_file(path: &Path) -> io::Result<bool> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileTypeExt;
        if optional(fs::symlink_metadata(path))?.is_some_and(|m| m.file_type().is_symlink_dir()) {
            return Ok(optional(fs::remove_dir(path))?.is_some());
        }
    }
    Ok(optional(fs::remove_file(path))?.is_some())
}
