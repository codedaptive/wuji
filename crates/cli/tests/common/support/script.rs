use std::{fs, path::Path};

#[cfg(unix)]
pub fn script(path: &Path, bytes: &[u8]) {
    use std::os::unix::fs::PermissionsExt;
    fs::write(path, bytes).unwrap(); fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
}
