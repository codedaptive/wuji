use std::fs::{self, Metadata};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

pub fn executable(folder: &Path, name: &str) -> bool {
    fs::metadata(folder.join(name)).is_ok_and(|meta| runnable(&meta))
}

#[cfg(unix)]
fn runnable(meta: &Metadata) -> bool {
    meta.is_file() && meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn runnable(meta: &Metadata) -> bool {
    meta.is_file()
}
