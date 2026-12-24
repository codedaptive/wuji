use std::fs;

#[cfg(unix)]
pub(crate) fn has_exec_bit(meta: &fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
pub(crate) fn has_exec_bit(_meta: &fs::Metadata) -> bool {
    true
}
