use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

pub fn executable(folder: &Path, name: &str) -> bool {
    fs::metadata(folder.join(name)).is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}
