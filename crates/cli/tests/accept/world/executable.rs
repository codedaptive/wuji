use std::fs::{self, Metadata};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

pub fn executable(folder: &Path, name: &str) -> bool {
    candidates(name).iter().any(|file| fs::metadata(folder.join(file)).is_ok_and(|meta| runnable(&meta)))
}

#[cfg(unix)]
fn candidates(name: &str) -> [String; 1] {
    [name.to_string()]
}

#[cfg(not(unix))]
fn candidates(name: &str) -> [String; 2] {
    [name.to_string(), format!("{name}.exe")]
}

#[cfg(unix)]
fn runnable(meta: &Metadata) -> bool {
    meta.is_file() && meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn runnable(meta: &Metadata) -> bool {
    meta.is_file()
}
