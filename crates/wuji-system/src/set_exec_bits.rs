use std::fs::File;
use std::io;

#[cfg(unix)]
pub(crate) fn set_exec_bits(file: &File, mode: u32) -> io::Result<()> {
    use std::fs::Permissions;
    use std::os::unix::fs::PermissionsExt;
    file.set_permissions(Permissions::from_mode(mode))
}

#[cfg(not(unix))]
pub(crate) fn set_exec_bits(_file: &File, _mode: u32) -> io::Result<()> {
    Ok(())
}
